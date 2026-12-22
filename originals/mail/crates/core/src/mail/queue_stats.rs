use super::Mail;
use crate::Result;
use crate::secret::unix_now;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, sqlx::FromRow)]
pub struct QueueStats {
    pub open: i64,
    pub deferred: i64,
    pub due: i64,
    pub failed_unnotified: i64,
    pub oldest_open_seconds: i64,
}

impl Mail {
    pub async fn queue_stats(&self) -> Result<QueueStats> {
        let now = unix_now();
        Ok(sqlx::query_as(
            "SELECT \
               count(*) FILTER (WHERE finished_at IS NULL) AS open, \
               count(*) FILTER (WHERE finished_at IS NULL AND attempts > 0) AS deferred, \
               count(*) FILTER (WHERE finished_at IS NULL AND next_attempt_at <= $1) AS due, \
               count(*) FILTER (WHERE finished_at IS NOT NULL AND dsn_needed AND dsn_sent_at IS NULL \
                 AND EXISTS (SELECT 1 FROM mail_queue_recipients r WHERE r.queue_id = mail_queue.id AND r.status = 'failed')) \
                 AS failed_unnotified, \
               COALESCE(max($1 - created_at) FILTER (WHERE finished_at IS NULL), 0)::bigint AS oldest_open_seconds \
             FROM mail_queue",
        )
        .bind(now)
        .fetch_one(&self.db)
        .await?)
    }
}
