use serde_json::Value;

use super::Wiki;
use super::model::Role;
use super::text::{blank_document, is_valid_document};
use super::versions::write_version;
use crate::secret::unix_now;
use crate::{Error, Result};

const MAX_TITLE: usize = 250;

pub(super) fn clean_title(title: &str) -> Result<String> {
    let title = title.trim();
    if title.chars().count() > MAX_TITLE {
        return Err(Error::invalid("title", "use at most 250 characters"));
    }
    Ok(title.to_owned())
}

impl Wiki {
    pub(super) async fn insert_page(
        &self,
        user: i64,
        space: i64,
        parent: Option<i64>,
        title: &str,
        emoji: &str,
    ) -> Result<i64> {
        let now = unix_now();
        Ok(sqlx::query_scalar(
            "INSERT INTO wiki_pages (space_id, parent_id, position, title, emoji, owner_id, created_at, updated_at)
             VALUES ($1, $2, (SELECT coalesce(max(position), 0) + 10 FROM wiki_pages WHERE space_id = $1 AND parent_id IS NOT DISTINCT FROM $2),
                     $3, $4, $5, $6, $6) RETURNING id",
        )
        .bind(space)
        .bind(parent)
        .bind(title)
        .bind(emoji)
        .bind(user)
        .bind(now)
        .fetch_one(&self.db)
        .await?)
    }

    pub(super) async fn insert_published(
        &self,
        user: i64,
        space: i64,
        parent: Option<i64>,
        title: &str,
        emoji: &str,
        doc: &Value,
    ) -> Result<i64> {
        let page = self.insert_page(user, space, parent, title, emoji).await?;
        let mut tx = self.db.begin().await?;
        write_version(&mut tx, page, user, title, doc, "").await?;
        tx.commit().await?;
        Ok(page)
    }

    pub async fn create_page(
        &self,
        user: i64,
        space: i64,
        parent: Option<i64>,
        title: &str,
        template: Option<&str>,
        locale: &str,
    ) -> Result<i64> {
        self.require_space(space, user, Role::Edit).await?;
        let space_state: String = sqlx::query_scalar("SELECT state FROM wiki_spaces WHERE id = $1")
            .bind(space)
            .fetch_one(&self.db)
            .await?;
        if space_state != "current" {
            return Err(Error::invalid("space", "the space is archived"));
        }
        if let Some(parent) = parent {
            let found = self.require_editable(parent, user).await?;
            if found.space_id != space {
                return Err(Error::invalid("parent", "the parent is in another space"));
            }
        }
        let title = clean_title(title)?;
        let (doc, emoji, template_title) = match template {
            Some(id) => {
                let found = self.template(user, space, id, locale).await?;
                (found.doc, found.emoji, found.title)
            }
            None => (blank_document(), String::new(), String::new()),
        };
        let title = if title.is_empty() {
            template_title
        } else {
            title
        };
        let page = self
            .insert_page(user, space, parent, &title, &emoji)
            .await?;
        sqlx::query(
            "INSERT INTO wiki_drafts (page_id, user_id, title, doc, updated_at) VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(page)
        .bind(user)
        .bind(&title)
        .bind(&doc)
        .bind(unix_now())
        .execute(&self.db)
        .await?;
        Ok(page)
    }

    pub async fn set_page_look(
        &self,
        user: i64,
        page: i64,
        emoji: &str,
        cover: &str,
    ) -> Result<()> {
        self.require_editable(page, user).await?;
        if emoji.chars().count() > 8 || cover.len() > 64 {
            return Err(Error::invalid("emoji", "too long"));
        }
        self.require_cover(page, cover).await?;
        sqlx::query("UPDATE wiki_pages SET emoji = $2, cover = $3 WHERE id = $1")
            .bind(page)
            .bind(emoji)
            .bind(cover)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    async fn require_move_target(
        &self,
        user: i64,
        page: i64,
        to_space: i64,
        to_parent: Option<i64>,
    ) -> Result<()> {
        self.require_space(to_space, user, Role::Edit).await?;
        let Some(parent) = to_parent else {
            return Ok(());
        };
        let target = self.require_editable(parent, user).await?;
        if target.space_id != to_space {
            return Err(Error::invalid("parent", "the parent is in another space"));
        }
        if self.is_inside(parent, page).await? {
            return Err(Error::invalid("parent", "a page cannot move into itself"));
        }
        Ok(())
    }

    pub async fn move_page(
        &self,
        user: i64,
        page: i64,
        to_space: i64,
        to_parent: Option<i64>,
        before: Option<i64>,
    ) -> Result<()> {
        let source = self.require_editable(page, user).await?;
        self.require_move_target(user, page, to_space, to_parent)
            .await?;
        let mut tx = self.db.begin().await?;
        sqlx::query(
            "UPDATE wiki_pages SET parent_id = $2, space_id = $3, updated_at = $4 WHERE id = $1",
        )
        .bind(page)
        .bind(to_parent)
        .bind(to_space)
        .bind(unix_now())
        .execute(&mut *tx)
        .await?;
        if source.space_id != to_space {
            sqlx::query(
                "WITH RECURSIVE sub AS (
                     SELECT id FROM wiki_pages WHERE parent_id = $1
                     UNION ALL SELECT p.id FROM wiki_pages p JOIN sub ON p.parent_id = sub.id)
                 UPDATE wiki_pages SET space_id = $2 WHERE id IN (SELECT id FROM sub)",
            )
            .bind(page)
            .bind(to_space)
            .execute(&mut *tx)
            .await?;
            sqlx::query("UPDATE wiki_spaces SET home_page_id = NULL WHERE home_page_id = $1")
                .bind(page)
                .execute(&mut *tx)
                .await?;
        }
        let mut siblings: Vec<i64> = sqlx::query_scalar(
            "SELECT id FROM wiki_pages WHERE space_id = $1 AND parent_id IS NOT DISTINCT FROM $2 AND id <> $3
             ORDER BY position, id",
        )
        .bind(to_space)
        .bind(to_parent)
        .bind(page)
        .fetch_all(&mut *tx)
        .await?;
        let index = before
            .and_then(|b| siblings.iter().position(|id| *id == b))
            .unwrap_or(siblings.len());
        siblings.insert(index, page);
        let positions: Vec<i64> = (1..).map(|n| n * 10).take(siblings.len()).collect();
        sqlx::query(
            "UPDATE wiki_pages p SET position = v.pos FROM unnest($1::bigint[], $2::bigint[]) AS v(id, pos) WHERE p.id = v.id",
        )
        .bind(&siblings)
        .bind(&positions)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    async fn is_inside(&self, candidate: i64, ancestor: i64) -> Result<bool> {
        Ok(sqlx::query_scalar(
            "WITH RECURSIVE up AS (
                 SELECT id, parent_id FROM wiki_pages WHERE id = $1
                 UNION ALL SELECT p.id, p.parent_id FROM wiki_pages p JOIN up ON p.id = up.parent_id)
             SELECT EXISTS (SELECT 1 FROM up WHERE id = $2)",
        )
        .bind(candidate)
        .bind(ancestor)
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn set_state(&self, user: i64, page: i64, target: &str) -> Result<()> {
        if !["current", "archived", "trashed"].contains(&target) {
            return Err(Error::invalid("state", "use current, archived or trashed"));
        }
        let found = self.require_page(page, user, Role::Edit).await?;
        let now = unix_now();
        if target == "current" {
            return self
                .restore_state(page, &found.state, found.parent_id)
                .await;
        }
        if found.state != "current" {
            return Err(Error::invalid(
                "page",
                "the page is already archived or deleted",
            ));
        }
        let is_home: bool =
            sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM wiki_spaces WHERE home_page_id = $1)")
                .bind(page)
                .fetch_one(&self.db)
                .await?;
        if is_home {
            return Err(Error::invalid(
                "page",
                "the home page of a space cannot be removed",
            ));
        }
        sqlx::query(
            "WITH RECURSIVE sub AS (
                 SELECT id FROM wiki_pages WHERE id = $1
                 UNION ALL SELECT p.id FROM wiki_pages p JOIN sub ON p.parent_id = sub.id)
             UPDATE wiki_pages SET state = $2, state_at = $3
             WHERE id IN (SELECT id FROM sub) AND state = 'current'",
        )
        .bind(page)
        .bind(target)
        .bind(now)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    async fn restore_state(&self, page: i64, state: &str, parent: Option<i64>) -> Result<()> {
        if state == "current" {
            return Ok(());
        }
        let stamp: Option<i64> =
            sqlx::query_scalar("SELECT state_at FROM wiki_pages WHERE id = $1")
                .bind(page)
                .fetch_one(&self.db)
                .await?;
        sqlx::query(
            "WITH RECURSIVE sub AS (
                 SELECT id FROM wiki_pages WHERE id = $1
                 UNION ALL SELECT p.id FROM wiki_pages p JOIN sub ON p.parent_id = sub.id
                 WHERE p.state = $2 AND p.state_at IS NOT DISTINCT FROM $3)
             UPDATE wiki_pages SET state = 'current', state_at = NULL WHERE id IN (SELECT id FROM sub)",
        )
        .bind(page)
        .bind(state)
        .bind(stamp)
        .execute(&self.db)
        .await?;
        if let Some(parent) = parent {
            sqlx::query(
                "UPDATE wiki_pages SET parent_id = NULL
                 WHERE id = $1 AND EXISTS (SELECT 1 FROM wiki_pages WHERE id = $2 AND state <> 'current')",
            )
            .bind(page)
            .bind(parent)
            .execute(&self.db)
            .await?;
        }
        Ok(())
    }

    pub async fn purge_page(&self, user: i64, page: i64) -> Result<()> {
        let found = self.require_page(page, user, Role::Edit).await?;
        if found.state != "trashed" {
            return Err(Error::invalid(
                "page",
                "only pages in the trash can be deleted for good",
            ));
        }
        sqlx::query("DELETE FROM wiki_pages WHERE id = $1")
            .bind(page)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn purge_expired_trash(&self, days: i64) -> Result<u64> {
        let cutoff = crate::secret::unix_now() - days * 86_400;
        let done = sqlx::query("DELETE FROM wiki_pages p WHERE p.state = 'trashed' AND p.state_at < $1 AND NOT EXISTS (SELECT 1 FROM wiki_pages q WHERE q.id = p.parent_id AND q.state = 'trashed' AND q.state_at >= $1)")
            .bind(cutoff)
            .execute(&self.db)
            .await?;
        Ok(done.rows_affected())
    }

    pub(super) fn check_document(doc: &Value) -> Result<()> {
        if is_valid_document(doc) {
            Ok(())
        } else {
            Err(Error::invalid(
                "doc",
                "not a valid document or larger than 4 MiB",
            ))
        }
    }
}
