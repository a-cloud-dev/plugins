mod account;
mod events;
pub mod house;
mod keys;
mod marks;
mod names;
mod purse;
mod rooms;
mod rules;
mod saying;
mod short;
mod sync;
mod vault;
pub mod wire;

pub use keys::news;

use acloud::serde_json::{Value, json};

use self::house::{House, Session};
use self::wire::{Answered, Ask, Carried, Refusal, Reply, text};

const CLIENT: [&str; 2] = ["v3", "r0"];

pub fn answer(house: &dyn House, ask: &Ask) -> Reply {
    let parts: Vec<String> = ask.path.split('/').skip(1).map(wire::decoded).collect();
    let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
    routed(house, ask, &parts).unwrap_or_else(Reply::from)
}

fn routed(house: &dyn House, ask: &Ask, parts: &[&str]) -> Answered {
    let method = ask.method.as_str();
    if method == "OPTIONS" {
        return Ok(json!({}).into());
    }
    match (method, parts) {
        ("GET", [".well-known", "matrix", "client"]) => {
            return Ok(account::well_known(house).into());
        }
        ("GET", ["_matrix", "client", "versions"]) => return Ok(account::versions().into()),
        _ => {}
    }
    if let ["_matrix", "client", version, rest @ ..] = parts
        && CLIENT.contains(version)
    {
        match (method, rest) {
            ("GET", ["login"]) => return Ok(account::flows().into()),
            ("POST", ["login"]) => return Ok(account::login(house, ask)?.into()),
            _ => {}
        }
    }
    let me = house.session().ok_or_else(Refusal::nobody)?;
    match parts {
        ["_matrix", "client", "v1", "media", rest @ ..]
        | ["_matrix", "media", "v3" | "r0", rest @ ..] => media(house, method, rest, ask),
        ["_matrix", "client", "v1", "rooms", room, rest @ ..] => {
            let server = house.server();
            read(house, names::room_of(room, &server)?, rest, ask)
        }
        ["_matrix", "client", "unstable", short::NAME, "sync"] if ask.method == "POST" => {
            short::sync(house, &me, ask)
        }
        ["_matrix", "client", version, rest @ ..] if CLIENT.contains(version) => {
            client(house, &me, rest, ask)
        }
        _ => Err(Refusal::unrecognized()),
    }
}

fn media(house: &dyn House, method: &str, parts: &[&str], ask: &Ask) -> Answered {
    let server = house.server();
    match (method, parts) {
        ("GET", ["config"]) => Ok(json!({ "m.upload.size": house.largest() }).into()),
        ("POST", ["upload"]) => {
            let name = ask.asked().remove("filename").unwrap_or_default();
            let body = match &ask.stored {
                Some(stored) => Carried::Stored(stored.clone()),
                None => Carried::Bytes(ask.body.clone()),
            };
            let file = house.store(&name, &ask.media_type, &body)?;
            Ok(json!({ "content_uri": names::address(&file, &server) }).into())
        }
        ("GET", ["download" | "thumbnail", at, id, ..]) if *at == server => {
            let (file, body) = house.file(id)?;
            Ok(Reply {
                status: 200,
                media_type: file.media_type,
                name: Some(file.name),
                body,
                wait: None,
            })
        }
        ("GET", ["download" | "thumbnail", ..]) => Err(Refusal::missing("Unknown file")),
        _ => Err(Refusal::unrecognized()),
    }
}

fn client(house: &dyn House, me: &Session, parts: &[&str], ask: &Ask) -> Answered {
    let method = ask.method.as_str();
    match (method, parts) {
        ("GET", ["sync"]) => return sync::sync(house, me, ask),
        ("GET" | "POST", ["publicRooms"]) => return Ok(account::public_rooms()),
        (_, ["rooms", room, rest @ ..]) => {
            let server = house.server();
            let room = names::room_of(room, &server)?;
            return if method == "GET" {
                read(house, room, rest, ask)
            } else {
                change(house, room, rest, ask)
            };
        }
        (_, ["room_keys", rest @ ..]) => return vault::answer(house, rest, ask),
        ("POST", ["keys", "device_signing", "upload"]) => {
            return keys::set_crossing(house, me, ask);
        }
        (_, ["user", user, rest @ ..]) => return own(house, me, user, rest, ask),
        (_, ["pushrules", rest @ ..]) => return push_rules(house, rest, ask),
        _ => {}
    }
    let told = match parts {
        ["profile" | "presence" | "user_directory", ..] => people(house, me, parts, ask)?,
        ["keys" | "sendToDevice", ..] => private(house, me, parts, ask)?,
        ["joined_rooms" | "createRoom" | "join", ..] => entering(house, parts, ask)?,
        _ => general(house, me, parts, ask)?,
    };
    Ok(told.into())
}

fn general(house: &dyn House, me: &Session, parts: &[&str], ask: &Ask) -> Answered<Value> {
    let told = match (ask.method.as_str(), parts) {
        ("GET", ["capabilities"]) => account::capabilities(),
        ("GET", ["account", "whoami"]) => account::whoami(house, me),
        ("GET", ["account", "3pid"]) => json!({ "threepids": [] }),
        ("GET", ["thirdparty", "protocols"]) => json!({}),
        ("GET", ["pushers"]) => json!({ "pushers": [] }),
        ("GET", ["voip", "turnServer"]) => json!({}),
        ("POST", ["logout"]) => house.sign_out(false).map(|()| json!({}))?,
        ("POST", ["logout", "all"]) => house.sign_out(true).map(|()| json!({}))?,
        ("GET", ["devices"]) => account::devices(house, None)?,
        ("GET", ["devices", id]) => account::devices(house, Some(id))?,
        _ => return Err(Refusal::unrecognized()),
    };
    Ok(told)
}

fn people(house: &dyn House, me: &Session, parts: &[&str], ask: &Ask) -> Answered<Value> {
    match (ask.method.as_str(), parts) {
        ("GET", ["profile", user]) => account::profile(house, user, None),
        ("GET", ["profile", user, part]) => account::profile(house, user, Some(part)),
        ("GET", ["presence", user, "status"]) => account::presence(house, user),
        ("PUT", ["presence", user, "status"]) => account::set_presence(house, me, user, ask),
        ("POST", ["user_directory", "search"]) => account::directory(house, ask),
        _ => Err(Refusal::unrecognized()),
    }
}

fn private(house: &dyn House, me: &Session, parts: &[&str], ask: &Ask) -> Answered<Value> {
    match (ask.method.as_str(), parts) {
        ("POST", ["keys", "upload", ..]) => keys::upload(house, me, ask),
        ("POST", ["keys", "query"]) => keys::query(house, me, ask),
        ("POST", ["keys", "claim"]) => keys::claim(house, ask),
        ("GET", ["keys", "changes"]) => keys::changes(house, ask),
        ("POST", ["keys", "signatures", "upload"]) => keys::sign(house, me, ask),
        ("PUT", ["sendToDevice", kind, _]) => keys::post(house, kind, ask),
        _ => Err(Refusal::unrecognized()),
    }
}

fn entering(house: &dyn House, parts: &[&str], ask: &Ask) -> Answered<Value> {
    match (ask.method.as_str(), parts) {
        ("GET", ["joined_rooms"]) => rooms::joined_rooms(house),
        ("POST", ["createRoom"]) => rooms::create(house, ask),
        ("POST", ["join", room]) => rooms::join(house, room),
        _ => Err(Refusal::unrecognized()),
    }
}

fn read(house: &dyn House, room: &str, parts: &[&str], ask: &Ask) -> Answered {
    let whole = ask
        .asked()
        .get("format")
        .is_some_and(|text| text == "event");
    let told = match parts {
        ["state"] => rooms::state(house, room)?,
        ["state", kind] => rooms::fact(house, room, kind, "", whole)?,
        ["state", kind, key] => rooms::fact(house, room, kind, key, whole)?,
        ["members"] => rooms::members(house, room, ask)?,
        ["joined_members"] => rooms::joined_members(house, room)?,
        ["messages"] => saying::messages(house, room, ask)?,
        ["event", event] => saying::event(house, room, event)?,
        ["context", event] => saying::context(house, room, event, ask)?,
        ["threads"] => saying::threads(house, room, ask)?,
        ["relations", event] => saying::relations(house, room, (event, None), ask)?,
        ["relations", event, kind] | ["relations", event, kind, _] => {
            saying::relations(house, room, (event, Some(kind)), ask)?
        }
        _ => return Err(Refusal::unrecognized()),
    };
    Ok(told.into())
}

fn change(house: &dyn House, room: &str, parts: &[&str], ask: &Ask) -> Answered {
    let told = match (ask.method.as_str(), parts) {
        ("PUT", ["send", kind, transaction]) => {
            saying::send(house, room, (kind, transaction), ask)?
        }
        ("PUT", ["redact", event, transaction]) => saying::redact(house, room, event, transaction)?,
        ("PUT", ["state", kind] | ["state", kind, _]) => rooms::set_fact(house, room, kind, ask)?,
        ("PUT", ["typing", _]) => {
            let on = ask.json()?["typing"] == true;
            house.typing(room, on).map(|()| json!({}))?
        }
        ("POST", ["join"]) => house
            .join(room)
            .map(|()| json!({ "room_id": names::room(room, &house.server()) }))?,
        ("POST", ["leave"]) => house.leave(room).map(|()| json!({}))?,
        ("POST", ["forget"]) => json!({}),
        ("POST", [action @ ("invite" | "kick")]) => rooms::change(house, room, action, ask)?,
        ("POST", ["receipt", kind, event]) => receipt(house, room, (kind, event))?,
        ("POST", ["read_markers"]) => markers(house, room, &ask.json()?)?,
        _ => return Err(Refusal::unrecognized()),
    };
    Ok(told.into())
}

fn receipt(house: &dyn House, room: &str, (kind, event): (&str, &str)) -> Answered<Value> {
    let bare = names::event_of(event)?;
    match kind {
        "m.read" => house.read(room, bare, true)?,
        "m.read.private" => house.read(room, bare, false)?,
        "m.fully_read" => house.keep(Some(room), kind, &json!({ "event_id": event }))?,
        _ => return Err(Refusal::invalid("Unknown kind of receipt")),
    }
    Ok(json!({}))
}

fn markers(house: &dyn House, room: &str, body: &Value) -> Answered<Value> {
    for kind in ["m.fully_read", "m.read.private", "m.read"] {
        if let Some(event) = body.get(kind).and_then(Value::as_str) {
            receipt(house, room, (kind, event))?;
        }
    }
    Ok(json!({}))
}

fn own(house: &dyn House, me: &Session, user: &str, parts: &[&str], ask: &Ask) -> Answered {
    let server = house.server();
    let told = match (ask.method.as_str(), parts) {
        ("POST", ["filter"]) => account::filters(house, me, (user, None), ask)?,
        ("GET", ["filter", id]) => account::filters(house, me, (user, Some(id)), ask)?,
        ("GET" | "PUT", ["account_data", kind]) => {
            account::data(house, me, (user, None, kind), ask)?
        }
        ("GET" | "PUT", ["rooms", room, "account_data", kind]) => {
            let room = names::room_of(room, &server)?;
            account::data(house, me, (user, Some(room), kind), ask)?
        }
        ("GET", ["rooms", room, "tags"]) => {
            account::tags(house, me, (user, names::room_of(room, &server)?, None), ask)?
        }
        ("PUT" | "DELETE", ["rooms", room, "tags", tag]) => {
            let room = names::room_of(room, &server)?;
            account::tags(house, me, (user, room, Some(tag)), ask)?
        }
        _ => return Err(Refusal::unrecognized()),
    };
    Ok(told.into())
}

fn push_rules(house: &dyn House, parts: &[&str], ask: &Ask) -> Answered {
    let parts: Vec<&str> = parts
        .iter()
        .copied()
        .filter(|part| !part.is_empty())
        .collect();
    if ask.method != "GET" {
        return match parts.as_slice() {
            ["global", kind, name] => {
                Ok(account::notify(house, (kind, name), &ask.method, ask)?.into())
            }
            _ => Err(Refusal::forbidden("Only rules of a room can be changed")),
        };
    }
    let all = json!({ "global": rules::all(&house.rooms()?, house) });
    let mut found = &all;
    for part in &parts {
        found = found
            .as_array()
            .and_then(|rules| rules.iter().find(|one| text(one, "/rule_id") == Some(part)))
            .or_else(|| found.get(part))
            .ok_or_else(|| Refusal::missing("There is no such rule"))?;
    }
    Ok(found.clone().into())
}

pub use names::address as file_address;
