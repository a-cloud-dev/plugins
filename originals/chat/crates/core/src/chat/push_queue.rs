use serde_json::Value;
use sqlx::postgres::PgRow;
use sqlx::{FromRow, Row};

use super::Chat;
use super::json_column;
use crate::Result;
use crate::secret::unix_now;

const LEASE_SECONDS: i64 = 120;

#[derive(Clone, Debug, PartialEq)]
pub struct PushJob {
    pub id: i64,
    pub user_id: i64,
    pub app_id: String,
    pub pushkey: String,
    pub url: String,
    pub pushkey_ts: i64,
    pub pusher_data: Value,
    pub room_id: String,
    pub event_id: String,
    pub highlight: bool,
    pub attempts: i32,
}

impl FromRow<'_, PgRow> for PushJob {
    fn from_row(row: &PgRow) -> sqlx::Result<Self> {
        Ok(Self {
            id: row.try_get("id")?,
            user_id: row.try_get("user_id")?,
            app_id: row.try_get("app_id")?,
            pushkey: row.try_get("pushkey")?,
            url: row.try_get("url")?,
            pushkey_ts: row.try_get("pushkey_ts")?,
            pusher_data: json_column(row, "pusher_data")?,
            room_id: row.try_get("room_id")?,
            event_id: row.try_get("event_id")?,
            highlight: row.try_get("highlight")?,
            attempts: row.try_get("attempts")?,
        })
    }
}

impl Chat {
    pub async fn claim_push_jobs(&self, limit: i64) -> Result<Vec<PushJob>> {
        let now = unix_now();
        Ok(sqlx::query_as(
            "UPDATE chat_push_queue SET next_at = $2 WHERE id IN ( \
               SELECT id FROM chat_push_queue WHERE next_at <= $1 \
               ORDER BY id LIMIT $3 FOR UPDATE SKIP LOCKED) \
             RETURNING id, user_id, app_id, pushkey, url, pushkey_ts, pusher_data::text AS pusher_data, \
               room_id, event_id, highlight, attempts",
        )
        .bind(now)
        .bind(now + LEASE_SECONDS)
        .bind(limit.clamp(1, 200))
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn finish_push_job(&self, id: i64) -> Result<()> {
        sqlx::query("DELETE FROM chat_push_queue WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn retry_push_job(
        &self,
        id: i64,
        delay_seconds: i64,
        max_attempts: i32,
    ) -> Result<()> {
        sqlx::query(
            "WITH bumped AS (UPDATE chat_push_queue SET attempts = attempts + 1, next_at = $2 \
               WHERE id = $1 RETURNING id, attempts) \
             DELETE FROM chat_push_queue q USING bumped b WHERE q.id = b.id AND b.attempts >= $3",
        )
        .bind(id)
        .bind(unix_now() + delay_seconds)
        .bind(max_attempts)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn reject_pusher(&self, user_id: i64, app_id: &str, pushkey: &str) -> Result<()> {
        self.remove_pusher(user_id, app_id, pushkey)
            .await
            .or_else(|error| match error {
                crate::Error::NotFound => Ok(()),
                other => Err(other),
            })?;
        sqlx::query(
            "DELETE FROM chat_push_queue WHERE user_id = $1 AND app_id = $2 AND pushkey = $3",
        )
        .bind(user_id)
        .bind(app_id)
        .bind(pushkey)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn prune_push_queue(&self, older_than: i64) -> Result<u64> {
        let removed = sqlx::query("DELETE FROM chat_push_queue WHERE created_at < $1")
            .bind(older_than)
            .execute(&self.db)
            .await?;
        Ok(removed.rows_affected())
    }
}
