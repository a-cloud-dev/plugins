use acloud_api::ChatMember;
use acloud_core::chat::StoredEvent;
use serde_json::Value;

use super::names::Names;
use super::rooms::state_content;

pub(super) fn avatar_of(state: &[StoredEvent]) -> Option<String> {
    let uri = state_content(state, "m.room.avatar")?
        .get("url")?
        .as_str()?;
    acloud_matrix::media_id_of(uri).map(str::to_owned)
}

pub(super) fn can_manage(state: &[StoredEvent], viewer: &str) -> bool {
    if state
        .iter()
        .any(|event| event.event_type == "m.room.create" && event.sender == viewer)
    {
        return true;
    }
    let levels = state_content(state, "m.room.power_levels")
        .cloned()
        .unwrap_or(Value::Null);
    let needed = levels
        .get("events")
        .and_then(|events| events.get("m.room.name"))
        .and_then(Value::as_i64)
        .or_else(|| levels.get("state_default").and_then(Value::as_i64))
        .unwrap_or(50);
    level_of(&levels, viewer) >= needed
}

pub(super) fn role_of(power: i64) -> &'static str {
    match power {
        100.. => "admin",
        50.. => "moderator",
        _ => "member",
    }
}

pub(super) fn level_of(levels: &Value, mxid: &str) -> i64 {
    levels
        .get("users")
        .and_then(|users| users.get(mxid))
        .and_then(Value::as_i64)
        .or_else(|| levels.get("users_default").and_then(Value::as_i64))
        .unwrap_or(0)
}

pub(super) fn permissions(state: &[StoredEvent], viewer: &str) -> (bool, bool) {
    let creator = state
        .iter()
        .any(|event| event.event_type == "m.room.create" && event.sender == viewer);
    if creator {
        return (true, true);
    }
    let levels = state_content(state, "m.room.power_levels")
        .cloned()
        .unwrap_or(Value::Null);
    let mine = level_of(&levels, viewer);
    let needed = levels
        .get("events")
        .and_then(|events| events.get("m.room.message"))
        .and_then(Value::as_i64)
        .or_else(|| levels.get("events_default").and_then(Value::as_i64))
        .unwrap_or(0);
    let invite = levels.get("invite").and_then(Value::as_i64).unwrap_or(0);
    (mine >= needed, mine >= invite)
}

pub(super) fn members_of(state: &[StoredEvent], names: &Names) -> Vec<ChatMember> {
    let levels = state_content(state, "m.room.power_levels")
        .cloned()
        .unwrap_or(Value::Null);
    let creators: Vec<&str> = state
        .iter()
        .filter(|event| event.event_type == "m.room.create")
        .map(|event| event.sender.as_str())
        .collect();
    let mut found: Vec<ChatMember> = state
        .iter()
        .filter(|event| event.event_type == "m.room.member")
        .filter_map(|event| {
            let membership = event.content.get("membership")?.as_str()?;
            let mxid = event.state_key.clone()?;
            matches!(membership, "join" | "invite").then(|| ChatMember {
                username: Names::username(&mxid),
                name: names.name(&mxid),
                membership: membership.to_owned(),
                power: if creators.contains(&mxid.as_str()) {
                    100
                } else {
                    level_of(&levels, &mxid)
                },
                role: role_of(if creators.contains(&mxid.as_str()) {
                    100
                } else {
                    level_of(&levels, &mxid)
                })
                .to_owned(),
                user_id: mxid,
            })
        })
        .collect();
    found.sort_by(|a, b| {
        a.membership
            .cmp(&b.membership)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    found
}
