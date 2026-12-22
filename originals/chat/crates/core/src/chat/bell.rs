use serde_json::Value;

use super::append::NewEvent;
use super::room::RoomTx;
use crate::Result;
use crate::secret::unix_now;

impl RoomTx {
    pub(super) async fn insert_bell(
        &mut self,
        event: &NewEvent,
        stream_pos: i64,
        users: &[i64],
        highlights: &[bool],
    ) -> Result<()> {
        let body = event
            .content
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or_default();
        sqlx::query(
            "INSERT INTO suite_notifications (user_id, app, kind, title, details, href, created_at) \
             SELECT n.user_id, 'chat', CASE WHEN n.highlight THEN 'mention' ELSE 'direct' END, \
               COALESCE(NULLIF(u.display_name, ''), u.username, 'Chat') \
                 || CASE WHEN $8 <> '' THEN ': ' || left($8, 120) ELSE '' END, \
               jsonb_build_object('room', $1::text), '/chat/' || $1 || '?around=' || $3, $4 \
             FROM unnest($5::bigint[], $6::boolean[]) AS n(user_id, highlight) \
             JOIN chat_memberships m ON m.room_id = $1 AND m.user_id = n.user_id AND m.membership = 'join' \
             JOIN chat_rooms r ON r.room_id = $1 \
             LEFT JOIN users u ON lower(u.username) = split_part(substr($7, 2), ':', 1) \
             WHERE (n.highlight OR r.kind = 'dm') \
               AND NOT EXISTS (SELECT 1 FROM notification_preferences p \
                 WHERE p.user_id = n.user_id AND p.app = 'chat' AND NOT p.enabled)",
        )
        .bind(&self.head.room_id)
        .bind(stream_pos)
        .bind(&event.event_id)
        .bind(unix_now())
        .bind(users)
        .bind(highlights)
        .bind(&event.sender)
        .bind(body)
        .execute(&mut *self.tx)
        .await?;
        Ok(())
    }
}
