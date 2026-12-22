use super::Chat;
use super::event::{EVENT_COLUMNS, Membership, StoredEvent};
use super::read::View;
use crate::{Error, Result};

const STRIPPED_TYPES: [&str; 8] = [
    "m.room.create",
    "m.room.name",
    "m.room.avatar",
    "m.room.topic",
    "m.room.join_rules",
    "m.room.canonical_alias",
    "m.room.encryption",
    "m.room.history_visibility",
];

impl Chat {
    pub async fn state(&self, room_id: &str, user_id: i64) -> Result<Vec<StoredEvent>> {
        self.state_of_type(room_id, user_id, None).await
    }

    pub async fn state_event_for(
        &self,
        room_id: &str,
        user_id: i64,
        event_type: &str,
        state_key: &str,
    ) -> Result<Option<StoredEvent>> {
        let events = self
            .state_of_type(room_id, user_id, Some(event_type))
            .await?;
        Ok(events
            .into_iter()
            .find(|event| event.state_key.as_deref() == Some(state_key)))
    }

    pub async fn members(
        &self,
        room_id: &str,
        user_id: i64,
        membership: Option<Membership>,
    ) -> Result<Vec<StoredEvent>> {
        let events = self
            .state_of_type(room_id, user_id, Some("m.room.member"))
            .await?;
        Ok(events
            .into_iter()
            .filter(|event| {
                membership.is_none_or(|wanted| {
                    event
                        .content
                        .get("membership")
                        .and_then(|value| value.as_str())
                        == Some(wanted.as_str())
                })
            })
            .collect())
    }

    pub async fn state_at(&self, room_id: &str, stream_pos: i64) -> Result<Vec<StoredEvent>> {
        Ok(sqlx::query_as(&format!(
            "SELECT DISTINCT ON (e.event_type, e.state_key) {EVENT_COLUMNS} FROM chat_events e \
             WHERE e.room_id = $1 AND e.state_key IS NOT NULL AND e.stream_pos <= $2 \
             ORDER BY e.event_type, e.state_key, e.stream_pos DESC"
        ))
        .bind(room_id)
        .bind(stream_pos)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn stripped_state(&self, room_id: &str, user_id: i64) -> Result<Vec<StoredEvent>> {
        if self.view(room_id, user_id).await? != View::Invited {
            return Err(Error::Forbidden);
        }
        let types: Vec<String> = STRIPPED_TYPES
            .iter()
            .map(|name| (*name).to_owned())
            .collect();
        Ok(sqlx::query_as(&format!(
            "SELECT {EVENT_COLUMNS} FROM chat_events e WHERE e.event_id IN ( \
               SELECT c.event_id FROM chat_current_state c \
               WHERE c.room_id = $1 AND c.state_key = '' AND c.event_type = ANY($3) \
               UNION SELECT m.event_id FROM chat_memberships m WHERE m.room_id = $1 AND m.user_id = $2 \
               UNION SELECT c.event_id FROM chat_current_state c \
               JOIN chat_memberships m ON m.room_id = c.room_id AND m.user_id = $2 \
               JOIN chat_events i ON i.event_id = m.event_id \
               WHERE c.room_id = $1 AND c.event_type = 'm.room.member' AND c.state_key = i.sender) \
             ORDER BY e.stream_pos"
        ))
        .bind(room_id)
        .bind(user_id)
        .bind(&types)
        .fetch_all(&self.db)
        .await?)
    }

    async fn state_of_type(
        &self,
        room_id: &str,
        user_id: i64,
        event_type: Option<&str>,
    ) -> Result<Vec<StoredEvent>> {
        match self.view(room_id, user_id).await? {
            View::Joined => Ok(sqlx::query_as(&format!(
                "SELECT {EVENT_COLUMNS} FROM chat_current_state c \
                 JOIN chat_events e ON e.event_id = c.event_id \
                 WHERE c.room_id = $1 AND ($2::text IS NULL OR c.event_type = $2) \
                 ORDER BY c.event_type, c.state_key"
            ))
            .bind(room_id)
            .bind(event_type)
            .fetch_all(&self.db)
            .await?),
            View::Left { until } => {
                let events = self.state_at(room_id, until).await?;
                Ok(events
                    .into_iter()
                    .filter(|event| event_type.is_none_or(|wanted| event.event_type == wanted))
                    .collect())
            }
            View::Invited | View::Outside => Err(Error::Forbidden),
        }
    }
}
