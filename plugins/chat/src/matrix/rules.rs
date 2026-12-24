use acloud::serde_json::{Value, json};

use super::account::is_joined;
use super::house::{House, Notify, Room};
use super::names;

fn rule(id: &str, conditions: Value, actions: Value) -> Value {
    json!({ "rule_id": id, "default": true, "enabled": true, "conditions": conditions, "actions": actions })
}

fn loud() -> Value {
    json!(["notify", { "set_tweak": "sound", "value": "default" }, { "set_tweak": "highlight" }])
}

fn matching(key: &str, pattern: &str) -> Value {
    json!({ "kind": "event_match", "key": key, "pattern": pattern })
}

fn own(id: String, actions: &Value) -> Value {
    json!({ "rule_id": id, "default": false, "enabled": true, "actions": actions })
}

pub fn all(rooms: &[Room], house: &dyn House) -> Value {
    let server = house.server();
    let me = house
        .session()
        .map(|session| names::user(&session.person.id, &server));
    let quiet = |level: Notify| {
        rooms
            .iter()
            .filter(move |room| is_joined(room) && room.notify == level)
            .map(|room| names::room(&room.id, &server))
    };
    let mut first: Vec<Value> = quiet(Notify::Nothing)
        .map(|room| {
            let mut silent = own(room.clone(), &json!([]));
            silent["conditions"] = json!([matching("room_id", &room)]);
            silent
        })
        .collect();
    let mut master = rule(".m.rule.master", json!([]), json!([]));
    master["enabled"] = json!(false);
    first.insert(0, master);
    first.extend([
        rule(".m.rule.suppress_notices", json!([matching("content.msgtype", "m.notice")]), json!([])),
        rule(
            ".m.rule.is_user_mention",
            json!([{ "kind": "event_property_contains", "key": "content.m\\.mentions.user_ids", "value": me }]),
            loud(),
        ),
        rule(".m.rule.reaction", json!([matching("type", "m.reaction")]), json!([])),
    ]);
    let only_mentions: Vec<Value> = quiet(Notify::Mentions)
        .map(|room| own(room, &json!([])))
        .collect();
    let message = matching("type", "m.room.message");
    let sealed = matching("type", "m.room.encrypted");
    let two = json!({ "kind": "room_member_count", "is": "2" });
    json!({
        "override": first,
        "content": [],
        "room": only_mentions,
        "sender": [],
        "underride": [
            rule(
                ".m.rule.room_one_to_one",
                json!([two, message]),
                json!(["notify", { "set_tweak": "sound", "value": "default" }]),
            ),
            rule(
                ".m.rule.encrypted_room_one_to_one",
                json!([two, sealed]),
                json!(["notify", { "set_tweak": "sound", "value": "default" }]),
            ),
            rule(".m.rule.message", json!([message]), json!(["notify"])),
            rule(".m.rule.encrypted", json!([sealed]), json!(["notify"])),
        ],
    })
}

pub fn wanted(kind: &str, body: &Value) -> Notify {
    let actions = body["actions"].as_array();
    let is_loud = actions.is_some_and(|all| all.iter().any(|action| action == "notify"));
    match (is_loud, kind) {
        (true, _) => Notify::Everything,
        (false, "override") => Notify::Nothing,
        (false, _) => Notify::Mentions,
    }
}
