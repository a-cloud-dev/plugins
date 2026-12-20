use serde_json::Value;
use sqlx::FromRow;

use super::Wiki;
use super::model::{DraftState, PageNode, PageView, PersonRef, Reaction, Role};
use super::pages::clean_title;
use super::text::{blank_document, repair_document};
use super::versions::write_version;
use crate::secret::unix_now;
use crate::{Error, Result};

#[derive(FromRow)]
struct PageRow {
    id: i64,
    space_id: i64,
    parent_id: Option<i64>,
    title: String,
    emoji: String,
    cover: String,
    owner_id: i64,
    owner_name: String,
    state: String,
    role: i32,
    published: bool,
    version: i32,
    doc: Option<Value>,
    created_at: i64,
    last_editor_id: Option<i64>,
    last_editor: Option<String>,
    last_edited_at: Option<i64>,
    has_draft: bool,
    starred: bool,
    watching: bool,
}

impl Wiki {
    pub async fn page(&self, user: i64, id: i64) -> Result<PageView> {
        self.require_page(id, user, Role::View).await?;
        let row: PageRow = sqlx::query_as(
            "SELECT p.id, p.space_id, p.parent_id, p.title, p.emoji, p.cover, p.owner_id,
                    ou.display_name AS owner_name, p.state, wiki_page_role(p.id, $2) AS role,
                    p.published_version IS NOT NULL AS published, coalesce(v.number, 0) AS version, v.doc,
                    p.created_at, p.last_editor_id, le.display_name AS last_editor, p.last_edited_at,
                    EXISTS (SELECT 1 FROM wiki_drafts d WHERE d.page_id = p.id AND d.user_id = $2) AS has_draft,
                    EXISTS (SELECT 1 FROM wiki_stars x WHERE x.page_id = p.id AND x.user_id = $2) AS starred,
                    EXISTS (SELECT 1 FROM wiki_watchers w WHERE w.page_id = p.id AND w.user_id = $2) AS watching
             FROM wiki_pages p
             JOIN users ou ON ou.id = p.owner_id
             LEFT JOIN users le ON le.id = p.last_editor_id
             LEFT JOIN wiki_versions v ON v.id = p.published_version
             WHERE p.id = $1",
        )
        .bind(id)
        .bind(user)
        .fetch_one(&self.db)
        .await?;
        self.assemble(user, row).await
    }

    async fn assemble(&self, user: i64, row: PageRow) -> Result<PageView> {
        let labels: Vec<String> =
            sqlx::query_scalar("SELECT label FROM wiki_labels WHERE page_id = $1 ORDER BY label")
                .bind(row.id)
                .fetch_all(&self.db)
                .await?;
        let reactions: Vec<Reaction> = sqlx::query_as(
            "SELECT emoji, count(*) AS count, bool_or(user_id = $2) AS mine
             FROM wiki_reactions WHERE page_id = $1 GROUP BY emoji ORDER BY count(*) DESC, emoji",
        )
        .bind(row.id)
        .bind(user)
        .fetch_all(&self.db)
        .await?;
        let (viewers, restricted, backlinks) = self.page_extras(user, row.id).await?;
        let mut doc = match row.doc {
            Some(doc) => doc,
            None => self
                .own_draft(row.id, user)
                .await?
                .map_or_else(blank_document, |d| d.doc),
        };
        repair_document(&mut doc);
        Ok(PageView {
            id: row.id,
            space_id: row.space_id,
            parent_id: row.parent_id,
            title: row.title,
            emoji: row.emoji,
            cover: row.cover,
            owner: PersonRef {
                id: row.owner_id,
                name: row.owner_name,
            },
            state: row.state,
            role: row.role,
            published: row.published,
            version: row.version,
            doc,
            created_at: row.created_at,
            last_editor: row
                .last_editor_id
                .zip(row.last_editor)
                .map(|(id, name)| PersonRef { id, name }),
            last_edited_at: row.last_edited_at,
            has_draft: row.has_draft,
            starred: row.starred,
            watching: row.watching,
            labels,
            reactions,
            viewers,
            restricted,
            backlinks,
        })
    }

    async fn page_extras(&self, user: i64, id: i64) -> Result<(i64, bool, Vec<PageNode>)> {
        let viewers: i64 =
            sqlx::query_scalar("SELECT count(*) FROM wiki_visits WHERE page_id = $1")
                .bind(id)
                .fetch_one(&self.db)
                .await?;
        let restricted: bool = sqlx::query_scalar(
            "WITH RECURSIVE up AS (
                 SELECT id, parent_id FROM wiki_pages WHERE id = $1
                 UNION ALL SELECT p.id, p.parent_id FROM wiki_pages p JOIN up ON p.id = up.parent_id)
             SELECT EXISTS (SELECT 1 FROM wiki_restrictions r JOIN up ON up.id = r.page_id)",
        )
        .bind(id)
        .fetch_one(&self.db)
        .await?;
        let backlinks: Vec<PageNode> = sqlx::query_as(
            "SELECT p.id, p.space_id, p.parent_id, p.title, p.emoji, p.position, FALSE AS has_children, TRUE AS published
             FROM wiki_links l JOIN wiki_pages p ON p.id = l.source_id
             WHERE l.target_id = $2 AND p.state = 'current' AND wiki_page_role(p.id, $1) > 0
             ORDER BY lower(p.title) LIMIT 50",
        )
        .bind(user)
        .bind(id)
        .fetch_all(&self.db)
        .await?;
        Ok((viewers, restricted, backlinks))
    }

    async fn own_draft(&self, page: i64, user: i64) -> Result<Option<DraftState>> {
        let row: Option<(String, Value, i32, i64)> = sqlx::query_as(
            "SELECT title, doc, base_number, updated_at FROM wiki_drafts WHERE page_id = $1 AND user_id = $2",
        )
        .bind(page)
        .bind(user)
        .fetch_optional(&self.db)
        .await?;
        Ok(
            row.map(|(title, mut doc, base_number, updated_at)| DraftState {
                title,
                doc: {
                    repair_document(&mut doc);
                    doc
                },
                base_number,
                updated_at,
                from_draft: true,
                version: base_number,
            }),
        )
    }

    pub async fn edit_state(&self, user: i64, page: i64) -> Result<DraftState> {
        self.require_editable(page, user).await?;
        let current: (String, Option<Value>, i32) = sqlx::query_as(
            "SELECT p.title, v.doc, coalesce(v.number, 0) FROM wiki_pages p
             LEFT JOIN wiki_versions v ON v.id = p.published_version WHERE p.id = $1",
        )
        .bind(page)
        .fetch_one(&self.db)
        .await?;
        if let Some(mut draft) = self.own_draft(page, user).await? {
            draft.version = current.2;
            return Ok(draft);
        }
        Ok(DraftState {
            title: current.0,
            doc: {
                let mut doc = current.1.unwrap_or_else(blank_document);
                repair_document(&mut doc);
                doc
            },
            base_number: current.2,
            updated_at: unix_now(),
            from_draft: false,
            version: current.2,
        })
    }

    pub async fn save_draft(&self, user: i64, page: i64, title: &str, doc: &Value) -> Result<i64> {
        self.require_editable(page, user).await?;
        Self::check_document(doc)?;
        let title = clean_title(title)?;
        let now = unix_now();
        sqlx::query(
            "INSERT INTO wiki_drafts (page_id, user_id, title, doc, base_number, updated_at)
             VALUES ($1, $2, $3, $4, coalesce((SELECT v.number FROM wiki_pages p JOIN wiki_versions v ON v.id = p.published_version WHERE p.id = $1), 0), $5)
             ON CONFLICT (page_id, user_id) DO UPDATE SET title = $3, doc = $4, updated_at = $5",
        )
        .bind(page)
        .bind(user)
        .bind(title)
        .bind(doc)
        .bind(now)
        .execute(&self.db)
        .await?;
        Ok(now)
    }

    pub async fn discard_draft(&self, user: i64, page: i64) -> Result<()> {
        self.require_editable(page, user).await?;
        sqlx::query("DELETE FROM wiki_drafts WHERE page_id = $1 AND user_id = $2")
            .bind(page)
            .bind(user)
            .execute(&self.db)
            .await?;
        let published: Option<i64> =
            sqlx::query_scalar("SELECT published_version FROM wiki_pages WHERE id = $1")
                .bind(page)
                .fetch_one(&self.db)
                .await?;
        if published.is_none() {
            sqlx::query("DELETE FROM wiki_pages WHERE id = $1 AND owner_id = $2")
                .bind(page)
                .bind(user)
                .execute(&self.db)
                .await?;
        }
        Ok(())
    }

    pub async fn publish(
        &self,
        user: i64,
        page: i64,
        title: Option<String>,
        doc: Option<Value>,
        expected_version: Option<i32>,
        summary: &str,
    ) -> Result<i32> {
        let found = self.require_editable(page, user).await?;
        let draft = self.own_draft(page, user).await?;
        let title = title
            .or_else(|| draft.as_ref().map(|d| d.title.clone()))
            .unwrap_or(found.title.clone());
        let title = clean_title(&title)?;
        if title.is_empty() {
            return Err(Error::invalid("title", "a page needs a title"));
        }
        let doc = doc
            .or_else(|| draft.map(|d| d.doc))
            .ok_or_else(|| Error::invalid("doc", "there is nothing to publish"))?;
        Self::check_document(&doc)?;
        let before = self.previous(page).await?;
        if expected_version.is_some_and(|expected| expected != before.0) {
            return Err(Error::Changed);
        }
        let mut tx = self.db.begin().await?;
        let (number, found_now) = write_version(&mut tx, page, user, &title, &doc, summary).await?;
        sqlx::query("DELETE FROM wiki_drafts WHERE page_id = $1 AND user_id = $2")
            .bind(page)
            .bind(user)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        let fresh: Vec<i64> = found_now
            .mentions
            .iter()
            .copied()
            .filter(|m| !before.1.contains(m))
            .collect();
        self.announce(user, page, &title, number, &fresh).await?;
        Ok(number)
    }

    async fn previous(&self, page: i64) -> Result<(i32, Vec<i64>)> {
        let row: Option<(i32, Value)> = sqlx::query_as(
            "SELECT v.number, v.doc FROM wiki_pages p JOIN wiki_versions v ON v.id = p.published_version WHERE p.id = $1",
        )
        .bind(page)
        .fetch_optional(&self.db)
        .await?;
        Ok(row.map_or((0, Vec::new()), |(number, doc)| {
            (number, super::text::extract(&doc).mentions)
        }))
    }
}
