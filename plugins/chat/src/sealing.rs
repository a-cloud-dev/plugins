use std::collections::BTreeMap;

use acloud::prelude::*;
use acloud::serde_json::{Value, from_slice, json};

use crate::context::Caller;
use crate::matrix::wire::{Ask, Carried, Reply};
use crate::messenger::Details;
use crate::programs;
use crate::stations;

const HOME: &str = "cloud.invalid";
const ADDRESS: &str = "https://cloud.invalid";
pub const SECRETS: [&str; 5] = [
    "m.secret_storage.",
    "m.cross_signing.master",
    "m.cross_signing.self_signing",
    "m.cross_signing.user_signing",
    "m.megolm_backup.v1",
];

#[derive(Settings)]
struct Options {
    #[setting(default = false)]
    sealed_chats: bool,
}

#[data]
pub struct Wanted {
    device: String,
    method: String,
    path: String,
    #[serde(default)]
    query: String,
    #[serde(default)]
    body: Value,
}

#[data]
pub struct Told {
    status: u16,
    body: Value,
}

#[data]
#[derive(Clone)]
pub struct SealedRoom {
    pub me: String,
    pub room: String,
    pub people: Vec<Keeper>,
    pub can_write: bool,
}

#[data]
#[derive(Clone)]
pub struct Keeper {
    pub id: String,
    pub name: String,
}

pub fn keeper(caller: &Caller) -> Result<Option<String>> {
    Ok(is_permitted()?.then(|| user(&caller.id)))
}

pub fn is_permitted() -> Result<bool> {
    Ok(Options::load()?.sealed_chats)
}

pub fn user(person: &str) -> String {
    format!("@{person}:{HOME}")
}

pub fn sealed(caller: &Caller, details: &Details) -> Option<SealedRoom> {
    details.room.encrypted.then(|| SealedRoom {
        me: user(&caller.id),
        room: format!("!{}:{HOME}", details.room.id),
        can_write: details.can_seal,
        people: details
            .members
            .iter()
            .map(|member| Keeper {
                id: user(&member.person),
                name: member.name.clone(),
            })
            .collect(),
    })
}

fn is_plain(part: &str) -> bool {
    !part.is_empty() && !part.contains(['%', '/', '\\', '?', '#']) && part != "." && part != ".."
}

fn is_open(caller: &Caller, method: &str, path: &str) -> bool {
    let parts: Vec<&str> = path.split('/').collect();
    if !parts.iter().all(|part| is_plain(part)) {
        return false;
    }
    match (method, parts.as_slice()) {
        (
            "POST",
            ["keys", "upload" | "query" | "claim"]
            | ["keys", "signatures" | "device_signing", "upload"],
        )
        | (
            "PUT",
            ["sendToDevice", _, _]
            | ["room_keys", "keys"]
            | ["rooms", _, "send", "m.room.encrypted", _],
        )
        | ("GET", ["room_keys", "version" | "keys"])
        | ("POST", ["room_keys", "version"]) => true,
        ("GET" | "PUT", ["user", person, "account_data", kind]) => {
            *person == user(&caller.id) && SECRETS.iter().any(|known| kind.starts_with(known))
        }
        _ => false,
    }
}

fn read(reply: &Reply) -> Value {
    match &reply.body {
        Carried::Bytes(bytes) => from_slice(bytes).unwrap_or(Value::Null),
        Carried::Stored(_) => Value::Null,
    }
}

fn answered(device: &str, ask: &Ask) -> Result<Told> {
    let reply = programs::answer(ask, device, (HOME, ADDRESS))?;
    Ok(Told {
        status: reply.status,
        body: read(&reply),
    })
}

pub fn ask(caller: &Caller, wanted: Wanted) -> Result<Told> {
    stations::standing(&caller.id, &wanted.device)?;
    if !is_open(caller, &wanted.method, &wanted.path) {
        return Err(Error::invalid("problem.state"));
    }
    let ask = Ask {
        path: format!("/_matrix/client/v3/{}", wanted.path),
        method: wanted.method,
        query: wanted.query,
        media_type: "application/json".to_owned(),
        body: match wanted.body {
            Value::Null => Vec::new(),
            body => body.to_string().into_bytes(),
        },
        stored: None,
    };
    answered(&wanted.device, &ask)
}

#[data]
pub struct Since {
    pub device: String,
    pub label: String,
    pub taken: i64,
    pub rings: BTreeMap<String, i64>,
}

pub fn news(caller: &Caller, since: &Since) -> Result<Value> {
    if !stations::arrives(&caller.id, &since.device, &since.label)? {
        return Ok(json!({ "ended": true }));
    }
    programs::news(&since.device, HOME, (since.taken, &since.rings))
}
