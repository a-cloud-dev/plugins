use serde_json::Value;

use super::Projects;
use super::activity;
use super::model::Role;
use super::rich;
use crate::iam::catalogue::PROJECT_MODERATE;
use crate::iam::{Held, Resource};
use crate::secret::unix_now;
use crate::{Error, Result};

impl Projects {
    pub async fn add_comment(&self, user: i64, issue: i64, body: &Value) -> Result<i64> {
        self.issue_access(user, issue, Role::Member).await?;
        let text = rich::plain_text(body)?;
        if text.is_empty() {
            return Err(Error::invalid("body", "write something"));
        }
        let mut tx = self.db.begin().await?;
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO issue_comments (issue_id, author_id, body, body_text, created_at) VALUES ($1, $2, $3::jsonb, $4, $5) RETURNING id",
        )
        .bind(issue)
        .bind(user)
        .bind(body.to_string())
        .bind(&text)
        .bind(unix_now())
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query("UPDATE issues SET updated_at = $2 WHERE id = $1")
            .bind(issue)
            .bind(unix_now())
            .execute(&mut *tx)
            .await?;
        let names = rich::mentions(&text);
        let mentioned: Vec<i64> = sqlx::query_scalar(
            "SELECT u.id FROM users u WHERE lower(u.username) = ANY($1) AND NOT u.is_disabled
             AND project_role(u.id, (SELECT project_id FROM issues WHERE id = $2)) > 0",
        )
        .bind(names.iter().map(|n| n.to_lowercase()).collect::<Vec<_>>())
        .bind(issue)
        .fetch_all(&mut *tx)
        .await?;
        activity::notify(&mut tx, issue, user, "mentioned", &mentioned).await?;
        sqlx::query("INSERT INTO issue_watchers (issue_id, user_id) SELECT $1, u FROM unnest($2::bigint[]) u ON CONFLICT DO NOTHING")
            .bind(issue)
            .bind(&mentioned)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT INTO issue_watchers (issue_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        )
        .bind(issue)
        .bind(user)
        .execute(&mut *tx)
        .await?;
        let watchers: Vec<i64> = activity::watcher_ids(&mut tx, issue)
            .await?
            .into_iter()
            .filter(|w| !mentioned.contains(w))
            .collect();
        activity::notify(&mut tx, issue, user, "commented", &watchers).await?;
        tx.commit().await?;
        Ok(id)
    }

    pub async fn edit_comment(&self, user: i64, comment: i64, body: &Value) -> Result<()> {
        let (issue, author) = self.comment_owner(comment).await?;
        self.issue_access(user, issue, Role::Member).await?;
        if author != Some(user) {
            return Err(Error::Forbidden);
        }
        let text = rich::plain_text(body)?;
        if text.is_empty() {
            return Err(Error::invalid("body", "write something"));
        }
        sqlx::query("UPDATE issue_comments SET body = $2::jsonb, body_text = $3, edited_at = $4 WHERE id = $1")
            .bind(comment)
            .bind(body.to_string())
            .bind(text)
            .bind(unix_now())
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn delete_comment(&self, user: i64, comment: i64) -> Result<()> {
        let (issue, author) = self.comment_owner(comment).await?;
        let (project, role) = self.issue_access(user, issue, Role::Member).await?;
        if author != Some(user) {
            self.iam
                .require_held(
                    user,
                    PROJECT_MODERATE,
                    Resource::project(project),
                    &Held::project(role.level()),
                )
                .await?;
        }
        sqlx::query("DELETE FROM issue_comments WHERE id = $1")
            .bind(comment)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    async fn comment_owner(&self, comment: i64) -> Result<(i64, Option<i64>)> {
        sqlx::query_as("SELECT issue_id, author_id FROM issue_comments WHERE id = $1")
            .bind(comment)
            .fetch_optional(&self.db)
            .await?
            .ok_or(Error::NotFound)
    }
}
