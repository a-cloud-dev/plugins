use sqlx::FromRow;

use super::locator::{Place, locate};
use super::store::NewDoc;
use super::text::chunks;
use super::{Kind, Search};
use crate::Result;

const TITLE_CHARS: usize = 80;
const TEXT_TYPES: [&str; 3] = ["m.text", "m.notice", "m.emote"];

#[derive(FromRow)]
struct EventRow {
    room_key: i64,
    ts: i64,
    sender_user: Option<i64>,
    redacted: bool,
    encrypted: bool,
    msgtype: Option<String>,
    body: Option<String>,
    room_name: Option<String>,
}

impl Search {
    pub(super) async fn index_chat(&self, stream_pos: i64) -> Result<()> {
        let row: Option<EventRow> = sqlx::query_as(
            "SELECT search_room_key(e.room_id) AS room_key, e.origin_server_ts / 1000 AS ts,
                    (SELECT u.id FROM users u WHERE u.username = split_part(substr(e.sender, 2), ':', 1)) AS sender_user,
                    e.redacted_by IS NOT NULL AS redacted,
                    EXISTS (SELECT 1 FROM chat_current_state s WHERE s.room_id = e.room_id
                            AND s.event_type = 'm.room.encryption') AS encrypted,
                    e.content ->> 'msgtype' AS msgtype,
                    COALESCE((SELECT x.content -> 'm.new_content' ->> 'body' FROM chat_events x
                              WHERE x.room_id = e.room_id AND x.sender = e.sender
                                AND x.content -> 'm.relates_to' ->> 'rel_type' = 'm.replace'
                                AND x.content -> 'm.relates_to' ->> 'event_id' = e.event_id
                              ORDER BY x.stream_pos DESC LIMIT 1), e.content ->> 'body') AS body,
                    (SELECT n.content ->> 'name' FROM chat_current_state s JOIN chat_events n ON n.event_id = s.event_id
                     WHERE s.room_id = e.room_id AND s.event_type = 'm.room.name' AND s.state_key = '') AS room_name
             FROM chat_events e WHERE e.stream_pos = $1 AND e.event_type = 'm.room.message'
               AND e.content -> 'm.relates_to' ->> 'rel_type' IS DISTINCT FROM 'm.replace'",
        )
        .bind(stream_pos)
        .fetch_optional(&self.db)
        .await?;
        let usable = |row: &EventRow| {
            !row.redacted
                && !row.encrypted
                && row
                    .msgtype
                    .as_deref()
                    .is_some_and(|kind| TEXT_TYPES.contains(&kind))
                && row
                    .body
                    .as_deref()
                    .is_some_and(|body| !body.trim().is_empty())
        };
        let Some(row) = row.filter(usable) else {
            return self.drop_doc(Kind::Chat, stream_pos).await;
        };
        let body = row.body.unwrap_or_default();
        let locators = vec![locate(Place::Room, row.room_key)];
        let doc_id = self
            .store_doc(&NewDoc {
                kind: Kind::Chat,
                ref_id: stream_pos,
                title: body.chars().take(TITLE_CHARS).collect(),
                path: row.room_name.unwrap_or_default(),
                author_id: row.sender_user,
                modified_at: row.ts,
                locators: locators.clone(),
            })
            .await?;
        self.store_chunks(doc_id, Kind::Chat, &locators, &chunks(&body))
            .await
    }

    pub(super) async fn purge_room(&self, room_key: i64) -> Result<()> {
        sqlx::query("DELETE FROM search_doc WHERE kind = $1 AND locators @> $2")
            .bind(Kind::Chat.code())
            .bind(vec![locate(Place::Room, room_key)])
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
