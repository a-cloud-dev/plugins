use acloud::blobs::Blob;
use acloud::prelude::*;

use super::removal::Kept;

#[acloud::resource("view", "share")]
#[derive(Table)]
#[table(unique(person, key))]
pub struct Conversation {
    pub id: Id,
    #[unique]
    pub room: String,
    pub kind: String,
    pub name: String,
    pub topic: String,
    pub encrypted: bool,
    pub past: bool,
    pub led: bool,
    pub shut: bool,
    pub last: i64,
    pub heard: Timestamp,
    #[unique]
    pub pair: Option<String>,
    #[person(stays)]
    pub person: String,
    pub key: String,
    pub made_at: Timestamp,
}

#[derive(Table)]
#[table(unique(person, key), unique(room, position))]
pub struct Said {
    pub id: Id,
    pub position: i64,
    #[unique]
    pub event: String,
    pub room: String,
    #[person(stays)]
    pub person: String,
    pub kind: String,
    pub emote: bool,
    #[person(stays)]
    pub whom: Option<String>,
    pub text: String,
    pub file: Option<Json<Blob>>,
    #[index]
    pub blob: Option<String>,
    #[index]
    pub node: Option<String>,
    pub shown: bool,
    #[index]
    pub root: Option<String>,
    pub quoted: Option<String>,
    #[index]
    pub about: Option<String>,
    pub replies: i32,
    pub edited: bool,
    pub redacted: bool,
    pub key: Option<String>,
    pub at: Timestamp,
}

#[derive(Table)]
#[table(unique(event, person), index(person, room, position))]
pub struct Mention {
    pub id: Id,
    pub event: String,
    pub room: String,
    #[person(goes)]
    pub person: String,
    pub position: i64,
}

#[derive(Table)]
pub struct Parting {
    pub id: Id,
    #[unique]
    pub event: String,
    pub room: String,
    #[person(stays)]
    pub person: String,
    pub key: String,
    #[index]
    pub blob: Option<String>,
    pub kept: Json<Vec<Kept>>,
    pub mentions: Json<Vec<String>>,
}

#[derive(Table)]
#[table(unique(room, person), index(person, state))]
pub struct Membership {
    pub id: Id,
    pub room: String,
    #[person(stays)]
    pub person: String,
    pub name: String,
    pub state: String,
    pub power: i32,
    pub position: i64,
    pub since: i64,
    pub read: i64,
    pub read_event: Option<String>,
    pub notify: String,
}

#[derive(Table)]
#[table(unique(room, person))]
pub struct Typing {
    pub id: Id,
    pub room: String,
    #[person(goes)]
    pub person: String,
    pub until: Timestamp,
}

#[derive(Table)]
pub struct Folder {
    pub id: Id,
    #[index]
    pub room: String,
    pub name: String,
}

#[derive(Table)]
pub struct Filed {
    pub id: Id,
    #[unique]
    pub event: String,
    #[references(Folder, on_delete = cascade)]
    #[index]
    pub folder: Id,
}

#[acloud::resource("view", "share")]
#[derive(Table)]
pub struct Searched {
    pub id: Id,
    #[unique]
    pub room: String,
    pub upto: i64,
    pub open: bool,
    pub settled: bool,
    pub takes: bool,
    #[person(goes)]
    #[index]
    pub stirred: String,
    pub tried: Option<Timestamp>,
    pub refused: Option<Timestamp>,
    pub crowded: bool,
}

impl Searched {
    pub fn is_exposed(&self) -> bool {
        self.takes && self.open
    }
}

#[acloud::resource("view", "share")]
#[derive(Table)]
#[table(unique(room, begins))]
pub struct Circle {
    pub id: Id,
    pub room: String,
    pub begins: i64,
    pub open: bool,
}

#[derive(Table)]
#[table(unique(room, person))]
pub struct Away {
    pub id: Id,
    pub room: String,
    #[person(goes)]
    #[index]
    pub person: String,
}

#[derive(Table)]
pub struct Owed {
    pub id: Id,
    pub kind: String,
    pub thing: String,
    pub step: String,
    #[index]
    pub room: String,
    #[person(goes)]
    #[index]
    pub person: String,
    pub people: Json<Vec<String>>,
    pub tried: Option<Timestamp>,
    pub since: Timestamp,
}
