use sqlx::{Postgres, Transaction};

use crate::Result;
use crate::secret::unix_now;

pub async fn log(
    tx: &mut Transaction<'_, Postgres>,
    issue: i64,
    actor: i64,
    field: &str,
    old: Option<&str>,
    new: Option<&str>,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO issue_activity (issue_id, actor_id, at, field, old_value, new_value) VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(issue)
    .bind(actor)
    .bind(unix_now())
    .bind(field)
    .bind(old)
    .bind(new)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn status_entered(
    tx: &mut Transaction<'_, Postgres>,
    issue: i64,
    status: i64,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO issue_status_log (issue_id, status_id, category, at)
         SELECT $1, id, category, $3 FROM statuses WHERE id = $2",
    )
    .bind(issue)
    .bind(status)
    .bind(unix_now())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn notify(
    tx: &mut Transaction<'_, Postgres>,
    issue: i64,
    actor: i64,
    kind: &str,
    recipients: &[i64],
) -> Result<()> {
    sqlx::query(
        "INSERT INTO issue_notifications (user_id, issue_id, actor_id, kind, created_at)
         SELECT DISTINCT u, $1, $2, $3, $5 FROM unnest($4::bigint[]) AS u
         WHERE u <> $2 AND project_role(u, (SELECT project_id FROM issues WHERE id = $1)) > 0
           AND NOT EXISTS (SELECT 1 FROM notification_preferences p WHERE p.user_id = u AND p.app = 'projects' AND NOT p.enabled)",
    )
    .bind(issue)
    .bind(actor)
    .bind(kind)
    .bind(recipients)
    .bind(unix_now())
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn watcher_ids(tx: &mut Transaction<'_, Postgres>, issue: i64) -> Result<Vec<i64>> {
    Ok(
        sqlx::query_scalar("SELECT user_id FROM issue_watchers WHERE issue_id = $1")
            .bind(issue)
            .fetch_all(&mut **tx)
            .await?,
    )
}
