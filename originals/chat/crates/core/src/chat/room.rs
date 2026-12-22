use sqlx::postgres::PgRow;
use sqlx::{FromRow, Postgres, Row, Transaction};

use super::Chat;
use super::event::{EVENT_COLUMNS, StoredEvent};
use super::server::lock_for_first_room;
use crate::secret::unix_now;
use crate::{Error, Result};

const AUTH_TYPES: [&str; 4] = [
    "m.room.create",
    "m.room.power_levels",
    "m.room.join_rules",
    "m.room.history_visibility",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomKind {
    Dm,
    Group,
    Space,
    TeamFolder,
}

impl RoomKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dm => "dm",
            Self::Group => "group",
            Self::Space => "space",
            Self::TeamFolder => "team_folder",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "dm" => Some(Self::Dm),
            "group" => Some(Self::Group),
            "space" => Some(Self::Space),
            "team_folder" => Some(Self::TeamFolder),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncryptionPolicy {
    Required,
    Allowed,
    Forbidden,
}

impl EncryptionPolicy {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::Allowed => "allowed",
            Self::Forbidden => "forbidden",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "required" => Some(Self::Required),
            "allowed" => Some(Self::Allowed),
            "forbidden" => Some(Self::Forbidden),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct NewRoom {
    pub room_id: String,
    pub room_version: String,
    pub creator_id: Option<i64>,
    pub kind: RoomKind,
    pub group_id: Option<i64>,
    pub team_folder_id: Option<i64>,
    pub encryption_policy: EncryptionPolicy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoomHead {
    pub room_id: String,
    pub room_version: String,
    pub creator_id: Option<i64>,
    pub kind: RoomKind,
    pub group_id: Option<i64>,
    pub team_folder_id: Option<i64>,
    pub encryption_policy: EncryptionPolicy,
    pub head_event_id: Option<String>,
    pub depth: i64,
    pub last_stream_pos: i64,
}

impl RoomHead {
    pub const fn next_depth(&self) -> i64 {
        self.depth + 1
    }
}

impl FromRow<'_, PgRow> for RoomHead {
    fn from_row(row: &PgRow) -> sqlx::Result<Self> {
        let kind: String = row.try_get("kind")?;
        let policy: String = row.try_get("encryption_policy")?;
        Ok(Self {
            room_id: row.try_get("room_id")?,
            room_version: row.try_get("room_version")?,
            creator_id: row.try_get("creator_id")?,
            kind: RoomKind::parse(&kind).ok_or(sqlx::Error::RowNotFound)?,
            group_id: row.try_get("group_id")?,
            team_folder_id: row.try_get("team_folder_id")?,
            encryption_policy: EncryptionPolicy::parse(&policy).ok_or(sqlx::Error::RowNotFound)?,
            head_event_id: row.try_get("head_event_id")?,
            depth: row.try_get("head_depth")?,
            last_stream_pos: row.try_get("last_stream_pos")?,
        })
    }
}

const HEAD_COLUMNS: &str = "room_id, room_version, creator_id, kind, group_id, team_folder_id, \
     encryption_policy, head_event_id, head_depth, last_stream_pos";

pub struct RoomTx {
    pub(super) tx: Transaction<'static, Postgres>,
    pub(super) head: RoomHead,
}

impl RoomTx {
    pub const fn head(&self) -> &RoomHead {
        &self.head
    }

    pub async fn state_event(
        &mut self,
        event_type: &str,
        state_key: &str,
    ) -> Result<Option<StoredEvent>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {EVENT_COLUMNS} FROM chat_current_state c \
             JOIN chat_events e ON e.event_id = c.event_id \
             WHERE c.room_id = $1 AND c.event_type = $2 AND c.state_key = $3"
        ))
        .bind(&self.head.room_id)
        .bind(event_type)
        .bind(state_key)
        .fetch_optional(&mut *self.tx)
        .await?)
    }

    pub async fn auth_state(&mut self) -> Result<Vec<StoredEvent>> {
        let types: Vec<String> = AUTH_TYPES.iter().map(|name| (*name).to_owned()).collect();
        Ok(sqlx::query_as(&format!(
            "SELECT {EVENT_COLUMNS} FROM chat_current_state c \
             JOIN chat_events e ON e.event_id = c.event_id \
             WHERE c.room_id = $1 AND c.state_key = '' AND c.event_type = ANY($2)"
        ))
        .bind(&self.head.room_id)
        .bind(&types)
        .fetch_all(&mut *self.tx)
        .await?)
    }

    pub async fn member_event(&mut self, state_key: &str) -> Result<Option<StoredEvent>> {
        self.state_event("m.room.member", state_key).await
    }

    pub async fn find_txn(
        &mut self,
        user_id: i64,
        device_id: &str,
        txn_id: &str,
    ) -> Result<Option<String>> {
        Ok(sqlx::query_scalar(
            "SELECT event_id FROM chat_events \
             WHERE txn_user_id = $1 AND txn_device_id = $2 AND room_id = $3 AND txn_id = $4",
        )
        .bind(user_id)
        .bind(device_id)
        .bind(&self.head.room_id)
        .bind(txn_id)
        .fetch_optional(&mut *self.tx)
        .await?)
    }

    pub async fn commit(self) -> Result<()> {
        self.tx.commit().await?;
        Ok(())
    }

    pub async fn rollback(self) -> Result<()> {
        self.tx.rollback().await?;
        Ok(())
    }
}

impl Chat {
    pub async fn lock_room(&self, room_id: &str) -> Result<RoomTx> {
        let mut tx = self.db.begin().await?;
        let head: RoomHead = sqlx::query_as(&format!(
            "SELECT {HEAD_COLUMNS} FROM chat_rooms WHERE room_id = $1 FOR UPDATE"
        ))
        .bind(room_id)
        .fetch_one(&mut *tx)
        .await?;
        Ok(RoomTx { tx, head })
    }

    pub async fn create_room(&self, room: &NewRoom) -> Result<RoomTx> {
        let mut tx = self.db.begin().await?;
        lock_for_first_room(&mut tx).await?;
        let head: RoomHead = sqlx::query_as(&format!(
            "INSERT INTO chat_rooms (room_id, room_version, creator_id, kind, group_id, \
             team_folder_id, encryption_policy, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             RETURNING {HEAD_COLUMNS}"
        ))
        .bind(&room.room_id)
        .bind(&room.room_version)
        .bind(room.creator_id)
        .bind(room.kind.as_str())
        .bind(room.group_id)
        .bind(room.team_folder_id)
        .bind(room.encryption_policy.as_str())
        .bind(unix_now())
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| Error::from(error).or_exists(&room.room_id))?;
        Ok(RoomTx { tx, head })
    }

    pub async fn room(&self, room_id: &str) -> Result<RoomHead> {
        Ok(sqlx::query_as(&format!(
            "SELECT {HEAD_COLUMNS} FROM chat_rooms WHERE room_id = $1"
        ))
        .bind(room_id)
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn set_encryption_policy(
        &self,
        room_id: &str,
        policy: EncryptionPolicy,
    ) -> Result<()> {
        let changed =
            sqlx::query("UPDATE chat_rooms SET encryption_policy = $2 WHERE room_id = $1")
                .bind(room_id)
                .bind(policy.as_str())
                .execute(&self.db)
                .await?;
        if changed.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }
}
