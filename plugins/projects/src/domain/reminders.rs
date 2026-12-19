use super::Projects;
use crate::Result;
use crate::secret::unix_now;

const DAY: i64 = 86_400;

impl Projects {
    pub async fn remind_due(&self) -> Result<u64> {
        let now = unix_now();
        let result = sqlx::query(
            "INSERT INTO issue_notifications (user_id, issue_id, kind, created_at)
             SELECT i.assignee_id, i.id, 'due', $1 FROM issues i
             WHERE i.assignee_id IS NOT NULL AND i.resolved_at IS NULL
               AND i.due_date <= to_char(to_timestamp($1 + $2) AT TIME ZONE 'UTC', 'YYYY-MM-DD')
               AND project_role(i.assignee_id, i.project_id) > 0
               AND NOT EXISTS (SELECT 1 FROM notification_preferences p WHERE p.user_id = i.assignee_id AND p.app = 'projects' AND NOT p.enabled)
             ON CONFLICT DO NOTHING",
        )
        .bind(now)
        .bind(DAY)
        .execute(&self.db)
        .await?;
        Ok(result.rows_affected())
    }
}
