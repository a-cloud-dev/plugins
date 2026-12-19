use super::Wiki;
use super::model::{Comment, NewComment, Role};
use crate::iam::catalogue::WIKI_MODERATE;
use crate::iam::{Held, Resource};
use crate::secret::unix_now;
use crate::{Error, Result};

const MAX_ANCHOR_BYTES: usize = 4000;

impl Wiki {
    pub async fn comments(&self, user: i64, page: i64) -> Result<Vec<Comment>> {
        self.require_page(page, user, Role::View).await?;
        Ok(sqlx::query_as(
            "SELECT c.id, c.page_id, c.parent_id, c.author_id, a.display_name AS author, c.body, c.anchor,
                    c.resolved_at, r.display_name AS resolved_by, c.created_at, c.edited_at
             FROM wiki_comments c LEFT JOIN users a ON a.id = c.author_id LEFT JOIN users r ON r.id = c.resolved_by
             WHERE c.page_id = $1 ORDER BY c.id",
        )
        .bind(page)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn add_comment(&self, user: i64, page: i64, input: &NewComment) -> Result<Comment> {
        let found = self.require_page(page, user, Role::Comment).await?;
        if found.state != "current" {
            return Err(Error::invalid(
                "page",
                "the page is archived or in the trash",
            ));
        }
        let body = input.body.trim();
        if body.is_empty() || body.chars().count() > 10_000 {
            return Err(Error::invalid("body", "use 1 to 10000 characters"));
        }
        let anchor = input.anchor.as_ref().filter(|value| !value.is_null());
        if anchor
            .is_some_and(|value| !value.is_object() || value.to_string().len() > MAX_ANCHOR_BYTES)
        {
            return Err(Error::invalid("anchor", "not a valid anchor"));
        }
        if let Some(parent) = input.parent_id {
            let top: Option<Option<i64>> = sqlx::query_scalar(
                "SELECT parent_id FROM wiki_comments WHERE id = $1 AND page_id = $2",
            )
            .bind(parent)
            .bind(page)
            .fetch_optional(&self.db)
            .await?;
            match top {
                None => return Err(Error::NotFound),
                Some(Some(_)) => {
                    return Err(Error::invalid("parentId", "replies cannot be nested"));
                }
                Some(None) => {}
            }
        }
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO wiki_comments (page_id, parent_id, author_id, body, anchor, created_at)
             VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
        )
        .bind(page)
        .bind(input.parent_id)
        .bind(user)
        .bind(body)
        .bind(anchor)
        .bind(unix_now())
        .fetch_one(&self.db)
        .await?;
        self.notify_comment(user, page, &found.title, body).await?;
        self.comments(user, page)
            .await?
            .into_iter()
            .find(|c| c.id == id)
            .ok_or(Error::NotFound)
    }

    async fn notify_comment(&self, author: i64, page: i64, title: &str, body: &str) -> Result<()> {
        let name: String = sqlx::query_scalar("SELECT display_name FROM users WHERE id = $1")
            .bind(author)
            .fetch_one(&self.db)
            .await?;
        let targets: Vec<i64> = sqlx::query_scalar(
            "SELECT u.id FROM users u WHERE u.id <> $1 AND ($3 LIKE '%@' || u.username || '%'
                OR u.id IN (SELECT user_id FROM wiki_watchers WHERE page_id = $2))",
        )
        .bind(author)
        .bind(page)
        .bind(body)
        .fetch_all(&self.db)
        .await?;
        for target in targets {
            if self.page_role(page, target).await? > 0 {
                self.tell(target, "comment", &name, title, page).await?;
            }
        }
        Ok(())
    }

    async fn own_or_admin(&self, user: i64, comment: i64) -> Result<(Comment, i64, Held)> {
        let page: i64 = sqlx::query_scalar("SELECT page_id FROM wiki_comments WHERE id = $1")
            .bind(comment)
            .fetch_optional(&self.db)
            .await?
            .ok_or(Error::NotFound)?;
        let found = self.require_page(page, user, Role::View).await?;
        let all = self.comments(user, page).await?;
        let one = all
            .into_iter()
            .find(|c| c.id == comment)
            .ok_or(Error::NotFound)?;
        Ok((one, page, found.held()))
    }

    pub async fn edit_comment(&self, user: i64, comment: i64, body: &str) -> Result<()> {
        let (one, _, _) = self.own_or_admin(user, comment).await?;
        if one.author_id != Some(user) {
            return Err(Error::Forbidden);
        }
        let body = body.trim();
        if body.is_empty() || body.chars().count() > 10_000 {
            return Err(Error::invalid("body", "use 1 to 10000 characters"));
        }
        sqlx::query("UPDATE wiki_comments SET body = $2, edited_at = $3 WHERE id = $1")
            .bind(comment)
            .bind(body)
            .bind(unix_now())
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn delete_comment(&self, user: i64, comment: i64) -> Result<()> {
        let (one, page, held) = self.own_or_admin(user, comment).await?;
        if one.author_id != Some(user) {
            self.iam
                .require_held(user, WIKI_MODERATE, Resource::page(page), &held)
                .await?;
        }
        sqlx::query("DELETE FROM wiki_comments WHERE id = $1")
            .bind(comment)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn resolve_comment(&self, user: i64, comment: i64, resolved: bool) -> Result<()> {
        let (one, page, held) = self.own_or_admin(user, comment).await?;
        self.iam
            .require_held(user, Role::Comment.action(), Resource::page(page), &held)
            .await?;
        if one.parent_id.is_some() {
            return Err(Error::invalid("comment", "resolve the thread, not a reply"));
        }
        sqlx::query("UPDATE wiki_comments SET resolved_at = CASE WHEN $2 THEN $3 END, resolved_by = CASE WHEN $2 THEN $4 END WHERE id = $1")
            .bind(comment)
            .bind(resolved)
            .bind(unix_now())
            .bind(user)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
