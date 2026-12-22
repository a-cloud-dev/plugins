use serde_json::{Value, json};
use sqlx::{FromRow, PgConnection};

use super::Chat;
use super::append::next_position;
use super::notice::{Notice, publish};
use crate::{Error, Result};

#[derive(Clone, Debug, PartialEq, Eq, FromRow)]
pub struct Receipt {
    pub room_id: String,
    pub user_id: i64,
    pub receipt_type: String,
    pub thread_id: String,
    pub event_id: String,
    pub event_pos: i64,
    pub ts: i64,
    pub stream_pos: i64,
}

async fn visible_event_pos(
    conn: &mut PgConnection,
    room_id: &str,
    user_id: i64,
    event_id: &str,
) -> Result<i64> {
    let joined: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM chat_memberships \
         WHERE room_id = $1 AND user_id = $2 AND membership = 'join')",
    )
    .bind(room_id)
    .bind(user_id)
    .fetch_one(&mut *conn)
    .await?;
    if !joined {
        return Err(Error::Forbidden);
    }
    Ok(sqlx::query_scalar(
        "SELECT e.stream_pos FROM chat_events e \
         JOIN chat_visibility_spans s ON s.room_id = e.room_id AND s.user_id = $3 \
         AND e.stream_pos >= s.from_pos AND (s.to_pos IS NULL OR e.stream_pos <= s.to_pos) \
         WHERE e.event_id = $1 AND e.room_id = $2",
    )
    .bind(event_id)
    .bind(room_id)
    .bind(user_id)
    .fetch_one(conn)
    .await?)
}

impl Chat {
    pub async fn set_receipt(
        &self,
        room_id: &str,
        user_id: i64,
        receipt_type: &str,
        thread_id: Option<&str>,
        event_id: &str,
        ts: i64,
    ) -> Result<bool> {
        let thread = thread_id.unwrap_or("");
        let mut tx = self.db.begin().await?;
        let event_pos = visible_event_pos(&mut tx, room_id, user_id, event_id).await?;
        let current: Option<i64> = sqlx::query_scalar(
            "SELECT event_pos FROM chat_receipts \
             WHERE room_id = $1 AND user_id = $2 AND receipt_type = $3 AND thread_id = $4 FOR UPDATE",
        )
        .bind(room_id)
        .bind(user_id)
        .bind(receipt_type)
        .bind(thread)
        .fetch_optional(&mut *tx)
        .await?;
        if current.is_some_and(|known| known >= event_pos) {
            return Ok(false);
        }
        let stream_pos = next_position(&mut tx, "ephemeral", 1).await?;
        sqlx::query(
            "INSERT INTO chat_receipts (room_id, user_id, receipt_type, thread_id, event_id, event_pos, ts, stream_pos) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             ON CONFLICT (room_id, user_id, receipt_type, thread_id) DO UPDATE SET \
             event_id = excluded.event_id, event_pos = excluded.event_pos, ts = excluded.ts, \
             stream_pos = excluded.stream_pos",
        )
        .bind(room_id)
        .bind(user_id)
        .bind(receipt_type)
        .bind(thread)
        .bind(event_id)
        .bind(event_pos)
        .bind(ts)
        .bind(stream_pos)
        .execute(&mut *tx)
        .await?;
        let notice = Notice::Receipt {
            room_id: room_id.to_owned(),
            stream_pos,
        };
        publish(&mut tx, &notice).await?;
        tx.commit().await?;
        Ok(true)
    }

    pub async fn set_read_markers(
        &self,
        room_id: &str,
        user_id: i64,
        fully_read: Option<&str>,
        read: Option<&str>,
        read_private: Option<&str>,
        ts: i64,
    ) -> Result<()> {
        if let Some(event_id) = read {
            self.set_receipt(room_id, user_id, "m.read", None, event_id, ts)
                .await?;
        }
        if let Some(event_id) = read_private {
            self.set_receipt(room_id, user_id, "m.read.private", None, event_id, ts)
                .await?;
        }
        if let Some(event_id) = fully_read {
            let content: Value = json!({ "event_id": event_id });
            self.set_account_data(user_id, Some(room_id), "m.fully_read", &content)
                .await?;
        }
        Ok(())
    }

    pub async fn receipts_since(&self, user_id: i64, since: i64) -> Result<Vec<Receipt>> {
        Ok(sqlx::query_as(
            "SELECT r.room_id, r.user_id, r.receipt_type, r.thread_id, r.event_id, r.event_pos, r.ts, r.stream_pos \
             FROM chat_memberships m JOIN chat_receipts r ON r.room_id = m.room_id \
             WHERE m.user_id = $1 AND m.membership = 'join' AND r.stream_pos > $2 \
             AND (r.receipt_type <> 'm.read.private' OR r.user_id = $1) \
             ORDER BY r.stream_pos",
        )
        .bind(user_id)
        .bind(since)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn room_receipts(&self, room_id: &str, user_id: i64) -> Result<Vec<Receipt>> {
        if self.view(room_id, user_id).await? != super::View::Joined {
            return Err(Error::Forbidden);
        }
        Ok(sqlx::query_as(
            "SELECT room_id, user_id, receipt_type, thread_id, event_id, event_pos, ts, stream_pos \
             FROM chat_receipts WHERE room_id = $1 \
             AND (receipt_type <> 'm.read.private' OR user_id = $2) ORDER BY stream_pos",
        )
        .bind(room_id)
        .bind(user_id)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn max_ephemeral_pos(&self) -> Result<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE((SELECT pos FROM chat_streams WHERE name = 'ephemeral'), 0)",
        )
        .fetch_one(&self.db)
        .await?)
    }
}
