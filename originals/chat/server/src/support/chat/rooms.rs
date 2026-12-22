use std::collections::HashMap;

use acloud_api::ChatRoomView;
use acloud_core::Cloud;
use acloud_core::chat::{Direction, Membership, RoomListItem, StoredEvent};
use serde_json::Value;

use super::messages;
use super::names::{Names, senders};

const ROOMS: i64 = 200;

pub struct Standing {
    pub list: Vec<ChatRoomView>,
    pub names: HashMap<String, String>,
}

pub(super) fn state_content<'a>(state: &'a [StoredEvent], kind: &str) -> Option<&'a Value> {
    state
        .iter()
        .find(|event| event.event_type == kind && event.state_key.as_deref() == Some(""))
        .map(|event| &event.content)
}

pub(super) fn text_in(state: &[StoredEvent], kind: &str, field: &str) -> String {
    state_content(state, kind)
        .and_then(|content| content.get(field))
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

pub(super) fn joined_members(state: &[StoredEvent], who: Membership) -> Vec<&StoredEvent> {
    state
        .iter()
        .filter(|event| {
            event.event_type == "m.room.member"
                && event.content.get("membership").and_then(Value::as_str) == Some(who.as_str())
        })
        .collect()
}

fn title(
    item: &RoomListItem,
    state: &[StoredEvent],
    names: &Names,
    viewer: &str,
) -> (String, Option<String>) {
    let named = text_in(state, "m.room.name", "name");
    let others: Vec<&str> = state
        .iter()
        .filter(|event| event.event_type == "m.room.member")
        .filter_map(|event| event.state_key.as_deref())
        .filter(|key| *key != viewer)
        .collect();
    let peer = (item.kind == "dm")
        .then(|| others.first().map(|mxid| Names::username(mxid)))
        .flatten();
    if !named.is_empty() {
        return (named, peer);
    }
    let shown: Vec<String> = others.iter().take(3).map(|mxid| names.name(mxid)).collect();
    (shown.join(", "), peer)
}

async fn last_message(
    cloud: &Cloud,
    room: &str,
    user: i64,
) -> acloud_core::Result<Option<StoredEvent>> {
    let recent = cloud
        .chat
        .timeline(room, user, Direction::Backward, None, None, 12)
        .await?;
    Ok(recent.events.into_iter().find(|event| {
        matches!(
            event.event_type.as_str(),
            "m.room.message" | "m.room.encrypted"
        ) && event.redacted_by.is_none()
    }))
}

async fn load_room_view(
    cloud: &Cloud,
    user_id: i64,
    viewer: &str,
    item: &RoomListItem,
    counts: (i64, i64),
) -> acloud_core::Result<ChatRoomView> {
    let invited = item.membership == "invite";
    let (state, last) = if invited {
        (
            cloud.chat.stripped_state(&item.room_id, user_id).await?,
            None,
        )
    } else {
        tokio::try_join!(
            cloud.chat.state(&item.room_id, user_id),
            last_message(cloud, &item.room_id, user_id),
        )?
    };
    let names = Names::load(cloud, senders(&state)).await?;
    let (name, peer) = title(item, &state, &names, viewer);
    Ok(ChatRoomView {
        id: item.room_id.clone(),
        name,
        kind: item.kind.clone(),
        encrypted: state_content(&state, "m.room.encryption").is_some(),
        invited,
        unread: counts.0,
        highlights: counts.1,
        preview: last
            .as_ref()
            .map(|event| messages::preview(event, &names))
            .unwrap_or_default(),
        latest_at: last.map_or(0, |event| event.origin_server_ts),
        peer,
        avatar: None,
    })
}

pub async fn unread_preview(
    cloud: &Cloud,
    user_id: i64,
    viewer: &str,
    limit: usize,
) -> acloud_core::Result<(i64, Vec<ChatRoomView>)> {
    let (rooms, counts) = tokio::try_join!(
        cloud
            .chat
            .rooms_of_user(user_id, Some(Membership::Join), ROOMS, 0),
        cloud.chat.unread_counts(user_id),
    )?;
    let unread_map: HashMap<String, (i64, i64)> = counts
        .into_iter()
        .filter(|c| c.notification_count > 0)
        .map(|c| (c.room_id, (c.notification_count, c.highlight_count)))
        .collect();
    let total: i64 = unread_map.values().map(|(count, _)| *count).sum();
    if unread_map.is_empty() {
        return Ok((0, Vec::new()));
    }
    let mut active: Vec<(&RoomListItem, (i64, i64))> = rooms
        .iter()
        .filter_map(|item| unread_map.get(&item.room_id).map(|c| (item, *c)))
        .collect();
    active.sort_by_key(|a| std::cmp::Reverse(a.1.0));
    active.truncate(limit);
    let mut views = Vec::with_capacity(active.len());
    for (item, counts) in active {
        views.push(load_room_view(cloud, user_id, viewer, item, counts).await?);
    }
    views.sort_by_key(|a| std::cmp::Reverse(a.latest_at));
    Ok((total, views))
}

pub async fn list(cloud: &Cloud, user_id: i64, viewer: &str) -> acloud_core::Result<Standing> {
    let (rooms, counts) = tokio::try_join!(
        cloud.chat.rooms_of_user(user_id, None, ROOMS, 0),
        cloud.chat.unread_counts(user_id),
    )?;
    let unread: HashMap<String, (i64, i64)> = counts
        .into_iter()
        .map(|count| {
            (
                count.room_id,
                (count.notification_count, count.highlight_count),
            )
        })
        .collect();
    let mut list = Vec::new();
    let mut by_id = HashMap::new();
    for item in rooms
        .iter()
        .filter(|item| matches!(item.membership.as_str(), "join" | "invite"))
    {
        let c = unread.get(&item.room_id).copied().unwrap_or_default();
        let view = load_room_view(cloud, user_id, viewer, item, c).await?;
        by_id.insert(view.id.clone(), view.name.clone());
        list.push(view);
    }
    list.sort_by(|a, b| {
        b.invited
            .cmp(&a.invited)
            .then(b.latest_at.cmp(&a.latest_at))
    });
    Ok(Standing { list, names: by_id })
}
