use acloud_api::{ChatCallState, ChatRoomDetail};
use acloud_core::Cloud;
use acloud_core::chat::{Direction, Membership, StoredEvent, View};
use acloud_matrix::Matrix;
use serde_json::Value;

use super::access::{avatar_of, can_manage, members_of, permissions};
use super::messages::{self, Context, Mode};
use super::names::{Names, senders};
use super::rooms::{joined_members, state_content, text_in};
use super::thread::{extra_events, thread_of};

const WINDOW: i64 = 80;
const MAX_WINDOW: i64 = 1000;
pub const CALL_MEMBER: &str = "org.matrix.msc3401.call.member";

async fn seen_by(
    cloud: &Cloud,
    room: &str,
    user_id: i64,
    viewer: &str,
    last_own: Option<&StoredEvent>,
    names: &Names,
) -> acloud_core::Result<Vec<String>> {
    let Some(last) = last_own else {
        return Ok(Vec::new());
    };
    let reader_ids: Vec<i64> = cloud
        .chat
        .room_receipts(room, user_id)
        .await?
        .into_iter()
        .filter(|r| r.receipt_type == "m.read" && r.event_pos >= last.stream_pos)
        .map(|r| r.user_id)
        .collect();
    if reader_ids.is_empty() {
        return Ok(Vec::new());
    }
    let usernames = cloud.chat.usernames(&reader_ids).await?;
    let mut who = Vec::with_capacity(usernames.len());
    for (_, username) in usernames {
        let mxid = format!("@{}:", username.to_lowercase());
        if !viewer.starts_with(&mxid) {
            who.push(names.name(&mxid));
        }
    }
    Ok(who)
}

async fn first_unread(
    cloud: &Cloud,
    room: &str,
    user_id: i64,
    shown: &[acloud_api::ChatMessage],
) -> Option<String> {
    let marker = cloud
        .chat
        .account_data(user_id, Some(room), "m.fully_read")
        .await
        .ok()??;
    let id = marker.get("event_id")?.as_str()?;
    let at = shown.iter().position(|message| message.id == id)?;
    shown
        .iter()
        .skip(at + 1)
        .find(|message| !message.own && message.kind != "state")
        .map(|message| message.id.clone())
}

pub struct Open<'a> {
    pub matrix: &'a Matrix,
    pub user_id: i64,
    pub viewer: &'a str,
    pub calls: bool,
    pub thread: Option<&'a str>,
    pub window: Option<i64>,
    pub around: Option<&'a str>,
    pub since: Option<i64>,
    pub query: Option<&'a str>,
    pub files_access: (acloud_api::ResourceAccess, bool),
}

async fn history(
    open: &Open<'_>,
    room: &str,
) -> acloud_core::Result<(acloud_core::chat::Timeline, i64)> {
    let cloud = &open.matrix.cloud;
    let from = match (open.around, open.since) {
        (Some(id), _) => Some(cloud.chat.event(room, open.user_id, id).await?.stream_pos),
        (None, Some(since)) => {
            cloud
                .chat
                .first_pos_since(room, open.user_id, since)
                .await?
        }
        (None, None) => None,
    };
    let limit = open
        .window
        .map_or(WINDOW, |wanted| wanted.clamp(WINDOW, MAX_WINDOW));
    let bound = from.map(|pos| pos - 1);
    let wide = if bound.is_some() { MAX_WINDOW } else { limit };
    let found = cloud
        .chat
        .timeline(room, open.user_id, Direction::Backward, None, bound, wide)
        .await?;
    Ok((found, wide))
}

pub async fn detail(open: &Open<'_>, room: &str) -> acloud_core::Result<ChatRoomDetail> {
    let cloud = &open.matrix.cloud;
    match cloud.chat.view(room, open.user_id).await? {
        View::Joined => {}
        View::Invited => return invitation(open, room).await,
        _ => return Err(acloud_core::Error::NotFound),
    }
    let state = cloud.chat.state(room, open.user_id).await?;
    let (window, limit) = history(open, room).await?;
    let has_more = window.has_more;
    let mut events = window.events;
    events.reverse();
    let names = Names::load(cloud, senders(&state).into_iter().chain(senders(&events))).await?;
    let extra = extra_events(cloud, room, open.user_id, &events).await;
    let ctx = Context {
        viewer: open.viewer,
        names: &names,
        extra: &extra,
        files_access: &open.files_access,
    };
    let shown = messages::build(&events, &ctx, &Mode::Main);
    let thread = match open.thread {
        Some(root) => thread_of(open, room, root, &names).await?,
        None => None,
    };
    let last_own = events
        .iter()
        .rev()
        .find(|event| event.sender == open.viewer && event.event_type == "m.room.message");
    let (can_send, can_invite) = permissions(&state, open.viewer);
    let encrypted = state_content(&state, "m.room.encryption").is_some();
    let kind = cloud.chat.room(room).await?.kind.as_str().to_owned();
    let typing = typing_names(open, room, &names);
    Ok(ChatRoomDetail {
        id: room.to_owned(),
        name: title_for_detail(&state, &names, open.viewer),
        topic: text_in(&state, "m.room.topic", "topic"),
        kind,
        encrypted,
        can_send: can_send && !encrypted,
        can_invite,
        members: members_of(&state, &names),
        has_more,
        window: limit,
        avatar: avatar_of(&state),
        notifications: open.matrix.notification_mode(open.user_id, room).await,
        can_manage: can_manage(&state, open.viewer),
        seen_by: seen_by(cloud, room, open.user_id, open.viewer, last_own, &names).await?,
        first_unread: first_unread(cloud, room, open.user_id, &shown).await,
        messages: shown,
        thread,
        hits: search_hits(open, room, &names).await?,
        typing,
        call: call_state(&state, open.calls),
    })
}

fn typing_names(open: &Open<'_>, room: &str, names: &Names) -> Vec<String> {
    open.matrix
        .typing_in(room)
        .iter()
        .filter(|who| who.as_str() != open.viewer)
        .map(|who| names.name(who))
        .collect()
}

fn title_for_detail(state: &[StoredEvent], names: &Names, viewer: &str) -> String {
    let named = text_in(state, "m.room.name", "name");
    if !named.is_empty() {
        return named;
    }
    let others: Vec<String> = joined_members(state, Membership::Join)
        .iter()
        .filter_map(|event| event.state_key.as_deref())
        .filter(|key| *key != viewer)
        .take(3)
        .map(|mxid| names.name(mxid))
        .collect();
    others.join(", ")
}

fn call_state(state: &[StoredEvent], available: bool) -> ChatCallState {
    let now = acloud_core::secret::unix_now().saturating_mul(1000);
    let active = state.iter().any(|event| {
        let expires = event
            .content
            .get("expires")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        event.event_type == CALL_MEMBER
            && event
                .content
                .as_object()
                .is_some_and(|content| !content.is_empty())
            && event.origin_server_ts.saturating_add(expires) > now
    });
    ChatCallState {
        available,
        active,
        code: None,
    }
}

async fn invitation(open: &Open<'_>, room: &str) -> acloud_core::Result<ChatRoomDetail> {
    let cloud = &open.matrix.cloud;
    let state = cloud.chat.stripped_state(room, open.user_id).await?;
    let names = Names::load(cloud, senders(&state)).await?;
    Ok(ChatRoomDetail {
        id: room.to_owned(),
        name: title_for_detail(&state, &names, open.viewer),
        topic: text_in(&state, "m.room.topic", "topic"),
        kind: cloud.chat.room(room).await?.kind.as_str().to_owned(),
        encrypted: state_content(&state, "m.room.encryption").is_some(),
        can_send: false,
        can_invite: false,
        members: Vec::new(),
        messages: Vec::new(),
        has_more: false,
        thread: None,
        typing: Vec::new(),
        hits: Vec::new(),
        seen_by: Vec::new(),
        first_unread: None,
        call: ChatCallState {
            available: false,
            active: false,
            code: None,
        },
        avatar: avatar_of(&state),
        notifications: String::from("all"),
        can_manage: false,
        window: 0,
    })
}

async fn search_hits(
    open: &Open<'_>,
    room: &str,
    names: &Names,
) -> acloud_core::Result<Vec<acloud_api::ChatSearchHit>> {
    let Some(term) = open
        .query
        .map(str::trim)
        .filter(|term| term.chars().count() >= 2)
    else {
        return Ok(Vec::new());
    };
    let found = open
        .matrix
        .cloud
        .chat
        .search_room(room, open.user_id, term, 30)
        .await?;
    Ok(found
        .into_iter()
        .map(|event| acloud_api::ChatSearchHit {
            sender_name: names.name(&event.sender),
            body: event
                .content
                .get("body")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .chars()
                .take(200)
                .collect(),
            at: event.origin_server_ts,
            id: event.event_id,
        })
        .collect())
}
