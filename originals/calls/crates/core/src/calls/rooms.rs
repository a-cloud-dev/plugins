use super::{Calls, MAX_TITLE_CHARS, NewRoom, ROOMS_LISTED, Room, generate_code, is_code};
use crate::iam::Resource;
use crate::iam::catalogue::{CALL_HOST, CALL_START};
use crate::secret::unix_now;
use crate::{Error, Result};

const ATTEMPTS: usize = 8;
const MAX_UID_CHARS: usize = 255;

fn clean_title(title: &str) -> Result<String> {
    let title = title.trim();
    if title.chars().count() > MAX_TITLE_CHARS || title.chars().any(char::is_control) {
        return Err(Error::invalid("title", "use at most 120 characters"));
    }
    Ok(title.to_owned())
}

impl Calls {
    pub async fn create_room(&self, owner_id: i64, new: NewRoom) -> Result<Room> {
        self.iam
            .require(owner_id, CALL_START, Resource::SYSTEM)
            .await?;
        let title = clean_title(&new.title)?;
        if new
            .event_uid
            .as_deref()
            .is_some_and(|uid| uid.is_empty() || uid.chars().count() > MAX_UID_CHARS)
        {
            return Err(Error::invalid("eventUid", "use 1 to 255 characters"));
        }
        for _ in 0..ATTEMPTS {
            let inserted: Option<Room> = sqlx::query_as(
                "INSERT INTO call_rooms (code, owner_id, title, event_uid, lobby, created_at) \
                 VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (code) DO NOTHING \
                 RETURNING id, code, owner_id, title, event_uid, lobby, chat, created_at",
            )
            .bind(generate_code())
            .bind(owner_id)
            .bind(&title)
            .bind(&new.event_uid)
            .bind(new.lobby)
            .bind(unix_now())
            .fetch_optional(&self.db)
            .await?;
            if let Some(room) = inserted {
                return Ok(room);
            }
        }
        Err(Error::Throttled)
    }

    pub async fn room(&self, code: &str) -> Result<Room> {
        if !is_code(code) {
            return Err(Error::NotFound);
        }
        Ok(sqlx::query_as(
            "SELECT id, code, owner_id, title, event_uid, lobby, chat, created_at \
             FROM call_rooms WHERE code = $1",
        )
        .bind(code)
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn rooms_of(&self, owner_id: i64) -> Result<Vec<Room>> {
        Ok(sqlx::query_as(
            "SELECT id, code, owner_id, title, event_uid, lobby, chat, created_at \
             FROM call_rooms WHERE owner_id = $1 ORDER BY created_at DESC, id DESC LIMIT $2",
        )
        .bind(owner_id)
        .bind(ROOMS_LISTED)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn set_chat(&self, owner_id: i64, code: &str, chat: bool) -> Result<Room> {
        let room = self.room(code).await?;
        if room.owner_id != owner_id {
            return Err(Error::Forbidden);
        }
        self.iam
            .require(owner_id, CALL_HOST, Resource::call(room.id))
            .await?;
        sqlx::query("UPDATE call_rooms SET chat = $2 WHERE id = $1")
            .bind(room.id)
            .bind(chat)
            .execute(&self.db)
            .await?;
        Ok(Room { chat, ..room })
    }
}
