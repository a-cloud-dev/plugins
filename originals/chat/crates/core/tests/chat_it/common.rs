use std::sync::atomic::{AtomicU64, Ordering};

use acloud_core::Cloud;
use acloud_core::chat::{
    Appended, EncryptionPolicy, MemberChange, Membership, NewEvent, NewRoom, RoomHead, RoomKind,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tempfile::TempDir;

pub const SERVER: &str = "chat.example";

static COUNTER: AtomicU64 = AtomicU64::new(1);

pub struct Setup {
    pub cloud: Cloud,
    pub db: PgPool,
    pub _dir: TempDir,
}

pub async fn setup(db: PgPool) -> Setup {
    let dir = tempfile::tempdir().expect("tempdir");
    let cloud = Cloud::with_pool(db.clone(), dir.path()).expect("cloud");
    cloud
        .chat
        .set_server_name(SERVER)
        .await
        .expect("server name");
    Setup {
        cloud,
        db,
        _dir: dir,
    }
}

pub async fn user(s: &Setup, name: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO users (username, display_name, password, created_at) VALUES ($1, $1, 'x', 0) RETURNING id",
    )
    .bind(name)
    .fetch_one(&s.db)
    .await
    .expect("user")
}

pub fn mxid(name: &str) -> String {
    format!("@{name}:{SERVER}")
}

pub fn event(
    head: &RoomHead,
    event_type: &str,
    state_key: Option<&str>,
    sender: &str,
    content: Value,
) -> NewEvent {
    let id = COUNTER.fetch_add(1, Ordering::Relaxed);
    let event_id = format!("$event{id}");
    let canonical = json!({
        "type": event_type, "sender": sender, "content": content, "depth": head.next_depth(),
    })
    .to_string();
    NewEvent {
        event_id,
        event_type: event_type.to_owned(),
        state_key: state_key.map(str::to_owned),
        sender: sender.to_owned(),
        origin_server_ts: 1_700_000_000_000 + i64::try_from(id).unwrap(),
        depth: head.next_depth(),
        prev_event: head.head_event_id.clone(),
        auth_events: Vec::new(),
        content,
        canonical,
        txn: None,
        member: None,
        redaction: None,
        notifications: Vec::new(),
    }
}

pub fn member_event(
    head: &RoomHead,
    actor: &str,
    target: &str,
    target_id: i64,
    membership: Membership,
) -> NewEvent {
    let mut new = event(
        head,
        "m.room.member",
        Some(&mxid(target)),
        &mxid(actor),
        json!({ "membership": membership.as_str() }),
    );
    new.member = Some(MemberChange {
        user_id: target_id,
        membership,
    });
    new
}

pub async fn create_room(s: &Setup, name: &str, creator: (&str, i64)) -> String {
    let room_id = format!("!{name}:{SERVER}");
    let mut tx = s
        .cloud
        .chat
        .create_room(&NewRoom {
            room_id: room_id.clone(),
            room_version: "11".to_owned(),
            creator_id: Some(creator.1),
            kind: RoomKind::Group,
            group_id: None,
            team_folder_id: None,
            encryption_policy: EncryptionPolicy::Allowed,
        })
        .await
        .expect("create room");
    let create = event(
        tx.head(),
        "m.room.create",
        Some(""),
        &mxid(creator.0),
        json!({ "creator": mxid(creator.0) }),
    );
    tx.insert(create).await.expect("create event");
    let join = member_event(tx.head(), creator.0, creator.0, creator.1, Membership::Join);
    tx.insert(join).await.expect("join event");
    tx.commit().await.expect("commit");
    room_id
}

pub async fn append(
    s: &Setup,
    room_id: &str,
    build: impl FnOnce(&RoomHead) -> NewEvent,
) -> Appended {
    let mut tx = s.cloud.chat.lock_room(room_id).await.expect("lock");
    let new = build(tx.head());
    let appended = tx.insert(new).await.expect("insert");
    tx.commit().await.expect("commit");
    appended
}

pub async fn say(s: &Setup, room_id: &str, sender: &str, text: &str) -> Appended {
    append(s, room_id, |head| {
        event(
            head,
            "m.room.message",
            None,
            &mxid(sender),
            json!({ "msgtype": "m.text", "body": text }),
        )
    })
    .await
}

pub async fn change_member(
    s: &Setup,
    room_id: &str,
    actor: &str,
    target: (&str, i64),
    membership: Membership,
) -> Appended {
    append(s, room_id, |head| {
        member_event(head, actor, target.0, target.1, membership)
    })
    .await
}

pub async fn set_state(
    s: &Setup,
    room_id: &str,
    sender: &str,
    event_type: &str,
    content: Value,
) -> Appended {
    append(s, room_id, |head| {
        event(head, event_type, Some(""), &mxid(sender), content)
    })
    .await
}

pub fn bodies(events: &[acloud_core::chat::StoredEvent]) -> Vec<String> {
    events
        .iter()
        .map(|found| match found.event_type.as_str() {
            "m.room.message" => found.content["body"].as_str().unwrap_or("").to_owned(),
            "m.room.member" => format!(
                "{}:{}",
                found.state_key.clone().unwrap_or_default(),
                found.content["membership"].as_str().unwrap_or("")
            ),
            other => other.to_owned(),
        })
        .collect()
}
