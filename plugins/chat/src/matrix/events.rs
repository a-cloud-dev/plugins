use acloud::serde_json::{Map, Value, json};

use super::house::{File, Member, Room, Said, Standing, Was, What};
use super::names;

pub const ROOM_VERSION: &str = "11";
const EVERYBODY: i32 = 0;
const MANAGES: i32 = 50;

pub struct Place<'a> {
    pub server: &'a str,
    pub room: &'a Room,
    pub members: &'a [Member],
}

fn msgtype(media_type: &str) -> &'static str {
    match media_type.split('/').next() {
        Some("image") => "m.image",
        Some("video") => "m.video",
        Some("audio") => "m.audio",
        _ => "m.file",
    }
}

fn file_content(server: &str, file: &File, caption: &str) -> Value {
    let body = if caption.is_empty() {
        &file.name
    } else {
        caption
    };
    json!({
        "msgtype": msgtype(&file.media_type),
        "body": body,
        "filename": file.name,
        "url": names::address(&file.id, server),
        "info": { "mimetype": file.media_type, "size": file.size },
    })
}

fn relation(said: &Said) -> Option<Value> {
    let quoted = said.quoted.as_deref().map(names::event);
    let Some(root) = said.root.as_deref().map(names::event) else {
        return quoted.map(|event| json!({ "m.in_reply_to": { "event_id": event } }));
    };
    let is_plain = quoted.is_none();
    let replied = quoted.unwrap_or_else(|| root.clone());
    Some(json!({
        "rel_type": "m.thread",
        "event_id": root,
        "is_falling_back": is_plain,
        "m.in_reply_to": { "event_id": replied },
    }))
}

fn message(server: &str, said: &Said, mut content: Value) -> Value {
    if let Some(relation) = relation(said) {
        content["m.relates_to"] = relation;
    }
    if !said.mentions.is_empty() {
        let named: Vec<String> = said
            .mentions
            .iter()
            .map(|person| names::user(person, server))
            .collect();
        content["m.mentions"] = json!({ "user_ids": named });
    }
    content
}

fn text_content(text: &str, emote: bool) -> Value {
    json!({ "msgtype": if emote { "m.emote" } else { "m.text" }, "body": text })
}

fn edit_content(about: &str, text: &str) -> Value {
    json!({
        "msgtype": "m.text",
        "body": format!("* {text}"),
        "m.new_content": { "msgtype": "m.text", "body": text },
        "m.relates_to": { "rel_type": "m.replace", "event_id": names::event(about) },
    })
}

fn levels(place: &Place) -> Value {
    let users: Map<String, Value> = place
        .members
        .iter()
        .filter(|member| member.power != EVERYBODY)
        .map(|member| {
            (
                names::user(&member.person.id, place.server),
                json!(member.power),
            )
        })
        .collect();
    json!({
        "users": users,
        "users_default": EVERYBODY,
        "events": { "m.room.name": MANAGES, "m.room.topic": MANAGES, "m.room.power_levels": 100 },
        "events_default": if place.room.led { MANAGES } else { EVERYBODY },
        "state_default": MANAGES,
        "invite": EVERYBODY,
        "kick": MANAGES,
        "ban": MANAGES,
        "redact": MANAGES,
    })
}

fn sealing() -> Value {
    json!({ "algorithm": "m.megolm.v1.aes-sha2" })
}

fn told(place: &Place, said: &Said) -> (&'static str, Option<String>, Value) {
    let blank = || Some(String::new());
    match &said.what {
        What::Text { text, emote } => {
            let content = text_content(text, *emote);
            ("m.room.message", None, message(place.server, said, content))
        }
        What::File { file, caption } => {
            let content = file_content(place.server, file, caption);
            ("m.room.message", None, message(place.server, said, content))
        }
        What::Edit { about, text } => ("m.room.message", None, edit_content(about, text)),
        What::Reaction { about, sign } => (
            "m.reaction",
            None,
            json!({ "m.relates_to": { "rel_type": "m.annotation", "event_id": names::event(about), "key": sign } }),
        ),
        What::Removal { about } => (
            "m.room.redaction",
            None,
            json!({ "redacts": names::event(about) }),
        ),
        What::Member { whom, state } => (
            "m.room.member",
            Some(names::user(&whom.id, place.server)),
            json!({ "membership": state, "displayname": whom.name }),
        ),
        What::Power => ("m.room.power_levels", blank(), levels(place)),
        What::Name(name) => ("m.room.name", blank(), json!({ "name": name })),
        What::Topic(topic) => ("m.room.topic", blank(), json!({ "topic": topic })),
        What::Sealed(content) => ("m.room.encrypted", None, content.clone()),
        What::Sealing => ("m.room.encryption", blank(), sealing()),
        What::Gone { was, .. } => {
            let kind = match was {
                Was::Message => "m.room.message",
                Was::Reaction => "m.reaction",
                Was::Sealed => "m.room.encrypted",
            };
            (kind, None, json!({}))
        }
    }
}

pub fn event(place: &Place, said: &Said) -> Value {
    let (kind, key, content) = told(place, said);
    let mut event = json!({
        "type": kind,
        "sender": names::user(&said.person, place.server),
        "content": content,
        "origin_server_ts": said.at,
        "event_id": names::event(&said.event),
        "room_id": names::room(&place.room.id, place.server),
        "unsigned": {},
    });
    if let Some(key) = key {
        event["state_key"] = json!(key);
    }
    if let What::Removal { about } = &said.what {
        event["redacts"] = json!(names::event(about));
    }
    if let Some(transaction) = &said.transaction {
        event["unsigned"]["transaction_id"] = json!(transaction);
    }
    if let What::Gone { by, .. } = &said.what {
        event["unsigned"]["redacted_because"] = json!({
            "type": "m.room.redaction",
            "event_id": names::event(&by.event),
            "sender": names::user(&by.person, place.server),
            "origin_server_ts": by.at,
            "redacts": names::event(&said.event),
            "content": { "redacts": names::event(&said.event) },
            "unsigned": {},
        });
    }
    event
}

pub fn events(place: &Place, said: &[Said]) -> Vec<Value> {
    said.iter().map(|one| event(place, one)).collect()
}

fn fact(place: &Place, kind: &str, key: &str, by: &str, content: &Value) -> Value {
    let word = kind.rsplit('.').next().unwrap_or(kind);
    let name = key.trim_start_matches('@').split(':').next().unwrap_or("");
    json!({
        "type": kind,
        "state_key": key,
        "sender": names::user(by, place.server),
        "content": content,
        "origin_server_ts": place.room.made_at,
        "event_id": names::event(&format!("{word}-{}-{name}", place.room.id)),
        "room_id": names::room(&place.room.id, place.server),
        "unsigned": {},
    })
}

pub fn member(place: &Place, member: &Member) -> Value {
    let state = match member.standing {
        Standing::Joined => "join",
        Standing::Invited => "invite",
    };
    let by = match member.standing {
        Standing::Joined => &member.person.id,
        Standing::Invited => &place.room.made_by,
    };
    let key = names::user(&member.person.id, place.server);
    let mut content = json!({ "membership": state, "displayname": member.person.name });
    if place.room.direct {
        content["is_direct"] = json!(true);
    }
    let mut event = fact(place, "m.room.member", &key, by, &content);
    event["origin_server_ts"] = json!(member.at);
    event
}

pub fn state(place: &Place) -> Vec<Value> {
    let room = place.room;
    let visible = if room.past { "shared" } else { "invited" };
    let mut facts = vec![
        (
            "m.room.create",
            json!({ "room_version": ROOM_VERSION, "creator": names::user(&room.made_by, place.server) }),
        ),
        ("m.room.power_levels", levels(place)),
        ("m.room.join_rules", json!({ "join_rule": "invite" })),
        (
            "m.room.history_visibility",
            json!({ "history_visibility": visible }),
        ),
        (
            "m.room.guest_access",
            json!({ "guest_access": "forbidden" }),
        ),
    ];
    if room.sealed {
        facts.push(("m.room.encryption", sealing()));
    }
    if !room.name.is_empty() && !room.direct {
        facts.push(("m.room.name", json!({ "name": room.name })));
    }
    if !room.topic.is_empty() {
        facts.push(("m.room.topic", json!({ "topic": room.topic })));
    }
    facts
        .iter()
        .map(|(kind, content)| fact(place, kind, "", &room.made_by, content))
        .chain(place.members.iter().map(|one| member(place, one)))
        .collect()
}
