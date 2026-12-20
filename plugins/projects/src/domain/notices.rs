use serde::Serialize;

use super::Projects;
use super::issue_read::ROW_SELECT;
use super::model::{IssueRow, Role};
use crate::Result;
use crate::secret::unix_now;

#[derive(Clone, Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Notice {
    pub id: i64,
    pub kind: String,
    pub issue_key: String,
    pub issue_summary: String,
    pub actor_name: Option<String>,
    pub created_at: i64,
    pub read: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Work {
    pub assigned: Vec<IssueRow>,
    pub recent: Vec<IssueRow>,
    pub unread: i64,
}

impl Projects {
    pub async fn assigned_issues(&self, user: i64, limit: i64) -> Result<Vec<IssueRow>> {
        Ok(sqlx::query_as(&format!(
            "{ROW_SELECT} WHERE i.assignee_id = $1 AND i.resolved_at IS NULL AND i.project_id IN (SELECT visible_projects($1))
             ORDER BY i.priority DESC, i.due_date NULLS LAST, i.updated_at DESC LIMIT $2"
        ))
        .bind(user)
        .bind(limit.clamp(1, 100))
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn work(&self, user: i64) -> Result<Work> {
        let recent_sql = format!(
            "{ROW_SELECT} JOIN issue_views v ON v.issue_id = i.id AND v.user_id = $1
             WHERE i.project_id IN (SELECT visible_projects($1)) ORDER BY v.viewed_at DESC LIMIT 10"
        );
        let recent = async {
            Ok::<Vec<IssueRow>, crate::Error>(
                sqlx::query_as(&recent_sql)
                    .bind(user)
                    .fetch_all(&self.db)
                    .await?,
            )
        };
        let (assigned, recent, unread) =
            tokio::try_join!(self.assigned_issues(user, 50), recent, self.unread(user))?;
        Ok(Work {
            assigned,
            recent,
            unread,
        })
    }

    pub async fn unread(&self, user: i64) -> Result<i64> {
        Ok(sqlx::query_scalar(
            "SELECT count(*) FROM issue_notifications n JOIN issues i ON i.id = n.issue_id
             WHERE n.user_id = $1 AND n.read_at IS NULL AND project_role($1, i.project_id) > 0",
        )
        .bind(user)
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn notices(&self, user: i64) -> Result<Vec<Notice>> {
        Ok(sqlx::query_as(
            "SELECT n.id, n.kind, p.key || '-' || i.number AS issue_key, i.summary AS issue_summary, a.display_name AS actor_name,
                    n.created_at, n.read_at IS NOT NULL AS read
             FROM issue_notifications n JOIN issues i ON i.id = n.issue_id JOIN projects p ON p.id = i.project_id
             LEFT JOIN users a ON a.id = n.actor_id
             WHERE n.user_id = $1 AND project_role($1, i.project_id) > 0 ORDER BY n.id DESC LIMIT 100",
        )
        .bind(user)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn read_notices(&self, user: i64, id: Option<i64>) -> Result<()> {
        sqlx::query("UPDATE issue_notifications SET read_at = $3 WHERE user_id = $1 AND read_at IS NULL AND ($2::bigint IS NULL OR id = $2)")
            .bind(user)
            .bind(id)
            .bind(unix_now())
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn viewed(&self, user: i64, issue: i64) -> Result<()> {
        self.issue_access(user, issue, Role::Viewer).await?;
        sqlx::query(
            "INSERT INTO issue_views (user_id, issue_id, viewed_at) VALUES ($1, $2, $3)
             ON CONFLICT (user_id, issue_id) DO UPDATE SET viewed_at = EXCLUDED.viewed_at",
        )
        .bind(user)
        .bind(issue)
        .bind(unix_now())
        .execute(&self.db)
        .await?;
        Ok(())
    }
}
