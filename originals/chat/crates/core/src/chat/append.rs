use serde_json::Value;
use sqlx::PgConnection;

use super::event::Membership;
use super::notice::{Notice, publish};
use super::room::RoomTx;
use crate::secret::unix_now;
use crate::{Error, Result};

pub const MAX_EVENT_BYTES: usize = 64 * 1024;
const MEMBER_TYPE: &str = "m.room.member";

#[derive(Clone, Debug)]
pub struct Txn {
    pub user_id: i64,
    pub device_id: String,
    pub txn_id: String,
}

#[derive(Clone, Copy, Debug)]
pub struct MemberChange {
    pub user_id: i64,
    pub membership: Membership,
}

#[derive(Clone, Debug)]
pub struct Redaction {
    pub target_event_id: String,
    pub pruned_canonical: String,
    pub pruned_content: Value,
}

#[derive(Clone, Debug)]
pub struct Notification {
    pub user_id: i64,
    pub highlight: bool,
    pub thread_id: String,
}

#[derive(Clone, Debug)]
pub struct NewEvent {
    pub event_id: String,
    pub event_type: String,
    pub state_key: Option<String>,
    pub sender: String,
    pub origin_server_ts: i64,
    pub depth: i64,
    pub prev_event: Option<String>,
    pub auth_events: Vec<String>,
    pub content: Value,
    pub canonical: String,
    pub txn: Option<Txn>,
    pub member: Option<MemberChange>,
    pub redaction: Option<Redaction>,
    pub notifications: Vec<Notification>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Appended {
    pub event_id: String,
    pub stream_pos: i64,
    pub depth: i64,
    pub is_duplicate: bool,
}

pub fn check_event_size(canonical: &str) -> Result<()> {
    if canonical.len() > MAX_EVENT_BYTES {
        return Err(Error::invalid("event", "larger than 64 KiB"));
    }
    Ok(())
}

pub(crate) async fn next_position(conn: &mut PgConnection, stream: &str, step: i64) -> Result<i64> {
    Ok(sqlx::query_scalar(
        "INSERT INTO chat_streams (name, pos) VALUES ($1, $2) \
             ON CONFLICT (name) DO UPDATE SET pos = chat_streams.pos + $2 RETURNING pos",
    )
    .bind(stream)
    .bind(step)
    .fetch_one(conn)
    .await?)
}

impl NewEvent {
    fn check(&self, tx: &RoomTx) -> Result<()> {
        check_event_size(&self.canonical)?;
        if self.depth != tx.head.next_depth() || self.prev_event != tx.head.head_event_id {
            return Err(Error::Changed);
        }
        let is_member_event = self.event_type == MEMBER_TYPE;
        if is_member_event != self.member.is_some() || (is_member_event && self.state_key.is_none())
        {
            return Err(Error::invalid(
                "member",
                "a membership event needs a state key and a member change, and nothing else may carry one",
            ));
        }
        Ok(())
    }
}

impl RoomTx {
    pub async fn insert(&mut self, event: NewEvent) -> Result<Appended> {
        event.check(self)?;
        if let Some(txn) = &event.txn
            && let Some(existing) = self
                .find_txn(txn.user_id, &txn.device_id, &txn.txn_id)
                .await?
        {
            return self.existing(existing).await;
        }
        let stream_pos = next_position(&mut self.tx, "events", 1).await?;
        self.insert_row(&event, stream_pos).await?;
        self.apply_state(&event, stream_pos).await?;
        self.apply_redaction(&event).await?;
        self.record_notifications(&event, stream_pos).await?;
        sqlx::query(
            "UPDATE chat_rooms SET head_event_id = $2, head_depth = $3, last_stream_pos = $4 \
             WHERE room_id = $1",
        )
        .bind(&self.head.room_id)
        .bind(&event.event_id)
        .bind(event.depth)
        .bind(stream_pos)
        .execute(&mut *self.tx)
        .await?;
        let notice = Notice::Event {
            room_id: self.head.room_id.clone(),
            stream_pos,
        };
        publish(&mut self.tx, &notice).await?;
        self.head.head_event_id = Some(event.event_id.clone());
        self.head.depth = event.depth;
        self.head.last_stream_pos = stream_pos;
        Ok(Appended {
            event_id: event.event_id,
            stream_pos,
            depth: event.depth,
            is_duplicate: false,
        })
    }

    pub async fn replay(&mut self, txn: &Txn) -> Result<Option<Appended>> {
        match self
            .find_txn(txn.user_id, &txn.device_id, &txn.txn_id)
            .await?
        {
            Some(existing) => Ok(Some(self.existing(existing).await?)),
            None => Ok(None),
        }
    }

    async fn existing(&mut self, event_id: String) -> Result<Appended> {
        let (stream_pos, depth): (i64, i64) =
            sqlx::query_as("SELECT stream_pos, depth FROM chat_events WHERE event_id = $1")
                .bind(&event_id)
                .fetch_one(&mut *self.tx)
                .await?;
        Ok(Appended {
            event_id,
            stream_pos,
            depth,
            is_duplicate: true,
        })
    }

    async fn insert_row(&mut self, event: &NewEvent, stream_pos: i64) -> Result<()> {
        let txn = event.txn.as_ref();
        let redacts = event
            .redaction
            .as_ref()
            .map(|found| found.target_event_id.as_str());
        sqlx::query(
            "INSERT INTO chat_events (stream_pos, event_id, room_id, depth, event_type, state_key, \
             sender, origin_server_ts, content, canonical, prev_event, auth_events, redacts, \
             txn_user_id, txn_device_id, txn_id) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9::jsonb, $10, $11, $12, $13, $14, $15, $16)",
        )
        .bind(stream_pos)
        .bind(&event.event_id)
        .bind(&self.head.room_id)
        .bind(event.depth)
        .bind(&event.event_type)
        .bind(&event.state_key)
        .bind(&event.sender)
        .bind(event.origin_server_ts)
        .bind(event.content.to_string())
        .bind(&event.canonical)
        .bind(&event.prev_event)
        .bind(&event.auth_events)
        .bind(redacts)
        .bind(txn.map(|found| found.user_id))
        .bind(txn.map(|found| found.device_id.as_str()))
        .bind(txn.map(|found| found.txn_id.as_str()))
        .execute(&mut *self.tx)
        .await
        .map_err(|error| Error::from(error).or_exists(&event.event_id))?;
        Ok(())
    }

    async fn apply_state(&mut self, event: &NewEvent, stream_pos: i64) -> Result<()> {
        let Some(state_key) = &event.state_key else {
            return Ok(());
        };
        sqlx::query(
            "INSERT INTO chat_current_state (room_id, event_type, state_key, event_id) \
             VALUES ($1, $2, $3, $4) \
             ON CONFLICT (room_id, event_type, state_key) DO UPDATE SET event_id = excluded.event_id",
        )
        .bind(&self.head.room_id)
        .bind(&event.event_type)
        .bind(state_key)
        .bind(&event.event_id)
        .execute(&mut *self.tx)
        .await?;
        if let Some(member) = event.member {
            self.apply_membership(member, &event.event_id, stream_pos)
                .await?;
        }
        Ok(())
    }

    async fn apply_membership(
        &mut self,
        member: MemberChange,
        event_id: &str,
        stream_pos: i64,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO chat_memberships (room_id, user_id, membership, event_id, stream_pos) \
             VALUES ($1, $2, $3, $4, $5) \
             ON CONFLICT (room_id, user_id) DO UPDATE SET membership = excluded.membership, \
             event_id = excluded.event_id, \
             stream_pos = CASE WHEN chat_memberships.membership = 'join' AND excluded.membership = 'join' \
             THEN chat_memberships.stream_pos ELSE excluded.stream_pos END",
        )
        .bind(&self.head.room_id)
        .bind(member.user_id)
        .bind(member.membership.as_str())
        .bind(event_id)
        .bind(stream_pos)
        .execute(&mut *self.tx)
        .await?;
        if member.membership == Membership::Join {
            sqlx::query(
                "INSERT INTO chat_visibility_spans (room_id, user_id, from_pos) VALUES ($1, $2, $3) \
                 ON CONFLICT (room_id, user_id) WHERE to_pos IS NULL DO NOTHING",
            )
        } else {
            sqlx::query(
                "UPDATE chat_visibility_spans SET to_pos = $3 \
                 WHERE room_id = $1 AND user_id = $2 AND to_pos IS NULL",
            )
        }
        .bind(&self.head.room_id)
        .bind(member.user_id)
        .bind(stream_pos)
        .execute(&mut *self.tx)
        .await?;
        Ok(())
    }

    async fn apply_redaction(&mut self, event: &NewEvent) -> Result<()> {
        let Some(redaction) = &event.redaction else {
            return Ok(());
        };
        let redacted = sqlx::query(
            "UPDATE chat_events SET content = $3::jsonb, canonical = $4, redacted_by = $5 \
             WHERE event_id = $1 AND room_id = $2 AND redacted_by IS NULL",
        )
        .bind(&redaction.target_event_id)
        .bind(&self.head.room_id)
        .bind(redaction.pruned_content.to_string())
        .bind(&redaction.pruned_canonical)
        .bind(&event.event_id)
        .execute(&mut *self.tx)
        .await?;
        if redacted.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    async fn record_notifications(&mut self, event: &NewEvent, stream_pos: i64) -> Result<()> {
        if event.notifications.is_empty() {
            return Ok(());
        }
        let users: Vec<i64> = event
            .notifications
            .iter()
            .map(|found| found.user_id)
            .collect();
        let highlights: Vec<bool> = event
            .notifications
            .iter()
            .map(|found| found.highlight)
            .collect();
        let threads: Vec<String> = event
            .notifications
            .iter()
            .map(|found| found.thread_id.clone())
            .collect();
        self.insert_notifications(event, stream_pos, &users, &highlights, &threads)
            .await?;
        self.insert_bell(event, stream_pos, &users, &highlights)
            .await?;
        self.insert_push_queue(event, stream_pos, &users, &highlights)
            .await
    }

    async fn insert_notifications(
        &mut self,
        event: &NewEvent,
        stream_pos: i64,
        users: &[i64],
        highlights: &[bool],
        threads: &[String],
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO chat_notifications (user_id, room_id, stream_pos, event_id, thread_id, highlight, created_at) \
             SELECT n.user_id, $1, $2, $3, n.thread_id, n.highlight, $4 \
             FROM unnest($5::bigint[], $6::boolean[], $7::text[]) AS n(user_id, highlight, thread_id) \
             JOIN chat_memberships m ON m.room_id = $1 AND m.user_id = n.user_id AND m.membership = 'join' \
             ON CONFLICT DO NOTHING",
        )
        .bind(&self.head.room_id)
        .bind(stream_pos)
        .bind(&event.event_id)
        .bind(unix_now())
        .bind(users)
        .bind(highlights)
        .bind(threads)
        .execute(&mut *self.tx)
        .await?;
        Ok(())
    }

    async fn insert_push_queue(
        &mut self,
        event: &NewEvent,
        stream_pos: i64,
        users: &[i64],
        highlights: &[bool],
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO chat_push_queue (user_id, app_id, pushkey, url, pushkey_ts, pusher_data, \
               room_id, event_id, highlight, next_at, created_at) \
             SELECT p.user_id, p.app_id, p.pushkey, p.data ->> 'url', p.created_at, p.data, $1, $3, n.highlight, $4, $4 \
             FROM unnest($5::bigint[], $6::boolean[]) AS n(user_id, highlight) \
             JOIN chat_memberships m ON m.room_id = $1 AND m.user_id = n.user_id AND m.membership = 'join' \
             JOIN chat_pushers p ON p.user_id = n.user_id AND p.kind = 'http' AND p.data ? 'url'",
        )
        .bind(&self.head.room_id)
        .bind(stream_pos)
        .bind(&event.event_id)
        .bind(unix_now())
        .bind(users)
        .bind(highlights)
        .execute(&mut *self.tx)
        .await?;
        Ok(())
    }
}
