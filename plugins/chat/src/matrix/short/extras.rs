use std::collections::BTreeMap;

use acloud::serde_json::{Map, Value, json};

use super::Turn;
use super::talk::{Sent, Talk};
use crate::matrix::house::{Room, Standing};
use crate::matrix::marks::Seen;
use crate::matrix::sync::{receipts, sorted};
use crate::matrix::wire::Answered;
use crate::matrix::{account, keys, names};

pub fn is_bare(extras: &Value) -> bool {
    let empty = |pointer: &str| {
        extras.pointer(pointer).is_none_or(|found| {
            found.as_array().is_some_and(Vec::is_empty)
                || found.as_object().is_some_and(Map::is_empty)
        })
    };
    [
        "/to_device/events",
        "/account_data/global",
        "/account_data/rooms",
        "/receipts/rooms",
        "/typing/rooms",
    ]
    .into_iter()
    .all(empty)
}

fn own(turn: &Turn, rooms: &[Room], talk: &mut Talk) -> Answered<Value> {
    let (revision, found) = turn.house.kept_since(talk.marks.kept)?;
    talk.marks.kept = revision;
    let (of_rooms, mut general) = sorted(found);
    let levels: BTreeMap<String, i64> = rooms
        .iter()
        .map(|room| (room.id.clone(), Seen::of(room).level))
        .collect();
    if general.is_empty() && talk.levels == levels && !levels.is_empty() {
        return Ok(json!({ "global": [], "rooms": by_name(turn, of_rooms) }));
    }
    if talk.levels != levels || levels.is_empty() {
        general.extend(account::shown(rooms, turn.house, turn.server)?);
        talk.levels = levels;
    }
    Ok(json!({ "global": general, "rooms": by_name(turn, of_rooms) }))
}

fn by_name(turn: &Turn, of_rooms: BTreeMap<String, Vec<Value>>) -> Map<String, Value> {
    of_rooms
        .into_iter()
        .map(|(room, events)| (names::room(&room, turn.server), json!(events)))
        .collect()
}

fn of_rooms(
    turn: &Turn,
    rooms: &[Room],
    before: &BTreeMap<String, Sent>,
    talk: &mut Talk,
) -> Answered<(Map<String, Value>, Map<String, Value>)> {
    let (mut read, mut typing) = (Map::new(), Map::new());
    for room in rooms {
        if room.standing != Standing::Joined || !talk.sent.contains_key(&room.id) {
            continue;
        }
        let seen = before.get(&room.id).map(|sent| &sent.seen);
        let name = names::room(&room.id, turn.server);
        if talk.has("receipts") && seen.is_none_or(|seen| seen.read != room.read) {
            let found = turn.house.receipts(&room.id)?;
            if !found.is_empty() {
                let content = receipts(turn.server, &found);
                read.insert(
                    name.clone(),
                    json!({ "type": "m.receipt", "content": content }),
                );
            }
        }
        let is_moved = seen.map_or(!room.typing.is_empty(), |seen| seen.typing != room.typing);
        if talk.has("typing") && is_moved {
            let people = room.typing.iter();
            let people: Vec<String> = people.map(|one| names::user(one, turn.server)).collect();
            let content = json!({ "user_ids": people });
            typing.insert(name, json!({ "type": "m.typing", "content": content }));
        }
        if let Some(sent) = talk.sent.get_mut(&room.id) {
            sent.seen.read = room.read;
            room.typing.clone_into(&mut sent.seen.typing);
        }
    }
    Ok((read, typing))
}

pub fn told(
    turn: &Turn,
    rooms: &[Room],
    before: &BTreeMap<String, Sent>,
    talk: &mut Talk,
) -> Answered<Value> {
    let mut told = json!({});
    if talk.has("to_device") {
        let since = talk
            .extras
            .get("to_device")
            .and_then(|one| one["since"].as_str());
        let taken = since.and_then(|text| text.parse().ok()).unwrap_or_default();
        let (post, last) = keys::mail(turn.house, taken)?;
        told["to_device"] = json!({ "events": post, "next_batch": last.to_string() });
    }
    if talk.has("e2ee") {
        let marks = talk.marks.clone();
        let since = Some(&marks).filter(|marks| !marks.people.is_empty());
        let locks = keys::locks(turn.house, since, &mut talk.marks)?;
        told["e2ee"] = json!({
            "device_lists": locks.lists,
            "device_one_time_keys_count": talk.marks.keys,
            "device_unused_fallback_key_types": locks.spare,
        });
    }
    if talk.has("account_data") {
        told["account_data"] = own(turn, rooms, talk)?;
    }
    let (read, typing) = of_rooms(turn, rooms, before, talk)?;
    if talk.has("receipts") {
        told["receipts"] = json!({ "rooms": read });
    }
    if talk.has("typing") {
        told["typing"] = json!({ "rooms": typing });
    }
    Ok(told)
}
