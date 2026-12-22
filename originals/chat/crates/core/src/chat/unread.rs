use sqlx::FromRow;

use super::Chat;
use crate::Result;

#[derive(Clone, Debug, PartialEq, Eq, FromRow)]
pub struct UnreadCount {
    pub room_id: String,
    pub notification_count: i64,
    pub highlight_count: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, FromRow)]
pub struct NotificationRow {
    pub room_id: String,
    pub event_id: String,
    pub stream_pos: i64,
    pub highlight: bool,
    pub created_at: i64,
    pub is_read: bool,
}

const COUNTS: &str = "SELECT n.room_id, count(*) AS notification_count, \
     count(*) FILTER (WHERE n.highlight) AS highlight_count \
     FROM chat_notifications n \
     JOIN chat_memberships m ON m.room_id = n.room_id AND m.user_id = n.user_id AND m.membership = 'join' \
     WHERE n.user_id = $1 AND ($2::text IS NULL OR n.room_id = $2) \
     AND n.stream_pos > COALESCE((SELECT max(r.event_pos) FROM chat_receipts r \
       WHERE r.room_id = n.room_id AND r.user_id = n.user_id \
       AND r.receipt_type IN ('m.read', 'm.read.private') \
       AND (r.thread_id = '' OR r.thread_id = n.thread_id)), 0) \
     GROUP BY n.room_id ORDER BY n.room_id";

impl Chat {
    pub async fn unread_counts(&self, user_id: i64) -> Result<Vec<UnreadCount>> {
        Ok(sqlx::query_as(COUNTS)
            .bind(user_id)
            .bind(None::<&str>)
            .fetch_all(&self.db)
            .await?)
    }

    pub async fn unread_in_room(&self, user_id: i64, room_id: &str) -> Result<UnreadCount> {
        let found: Option<UnreadCount> = sqlx::query_as(COUNTS)
            .bind(user_id)
            .bind(room_id)
            .fetch_optional(&self.db)
            .await?;
        Ok(found.unwrap_or(UnreadCount {
            room_id: room_id.to_owned(),
            notification_count: 0,
            highlight_count: 0,
        }))
    }

    pub async fn unread_total(&self, user_id: i64) -> Result<i64> {
        let counts = self.unread_counts(user_id).await?;
        Ok(counts.iter().map(|room| room.notification_count).sum())
    }

    pub async fn notifications(
        &self,
        user_id: i64,
        before: Option<i64>,
        only_highlight: bool,
        limit: i64,
    ) -> Result<Vec<NotificationRow>> {
        Ok(sqlx::query_as(
            "SELECT n.room_id, n.event_id, n.stream_pos, n.highlight, n.created_at, \
             (n.stream_pos <= COALESCE((SELECT max(r.event_pos) FROM chat_receipts r \
               WHERE r.room_id = n.room_id AND r.user_id = n.user_id \
               AND r.receipt_type IN ('m.read', 'm.read.private') \
               AND (r.thread_id = '' OR r.thread_id = n.thread_id)), 0)) AS is_read \
             FROM chat_notifications n \
             JOIN chat_memberships m ON m.room_id = n.room_id AND m.user_id = n.user_id AND m.membership = 'join' \
             WHERE n.user_id = $1 AND n.stream_pos < $2 AND (NOT $3 OR n.highlight) \
             ORDER BY n.stream_pos DESC LIMIT $4",
        )
        .bind(user_id)
        .bind(before.unwrap_or(i64::MAX))
        .bind(only_highlight)
        .bind(limit.clamp(1, 500))
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn prune_notifications(&self, older_than: i64) -> Result<u64> {
        let removed = sqlx::query("DELETE FROM chat_notifications WHERE created_at < $1")
            .bind(older_than)
            .execute(&self.db)
            .await?;
        Ok(removed.rows_affected())
    }
}
