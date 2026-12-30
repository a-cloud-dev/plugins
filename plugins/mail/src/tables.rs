use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::filters::{Actions, Conditions};

#[derive(Table)]
#[acloud::resource("view")]
pub struct Preference {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
    pub undo_seconds: i32,
    pub pane: String,
    pub after: String,
    pub reply_all: bool,
    pub previews: bool,
    pub layout: String,
    pub categories: String,
    pub density: String,
    pub notices: String,
    pub index_token: String,
    pub index_place: String,
    pub indexed_all: bool,
    pub told: i64,
    pub reminders: bool,
}

#[derive(Table)]
#[table(unique(person, keyword))]
pub struct Label {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub keyword: String,
    pub name: String,
    pub colour: String,
    pub hidden: bool,
}

#[derive(Table)]
#[table(unique(person, thread))]
pub struct Snooze {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub thread: String,
    pub messages: Json<Vec<String>>,
    #[index]
    pub until: Timestamp,
}

#[derive(Table)]
#[table(unique(person, thread))]
pub struct Mute {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub thread: String,
    pub made_at: Timestamp,
}

#[derive(Table)]
#[table(unique(person, submission), index(person, send_at))]
pub struct Outgoing {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub submission: String,
    pub draft: String,
    #[index]
    pub send_at: Timestamp,
    pub scheduled: bool,
}

#[derive(Table)]
#[table(unique(person, message))]
pub struct Writing {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub message: String,
    pub body: Json<Value>,
    pub quote: Json<Value>,
    #[index]
    pub gone_at: Option<Timestamp>,
    #[index]
    pub line: String,
}

#[derive(Table)]
#[table(unique(person, name))]
pub struct Template {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub name: String,
    pub subject: String,
    pub body: Json<Value>,
}

#[derive(Table)]
#[table(unique(person, name))]
pub struct Signature {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub name: String,
    pub body: Json<Value>,
    pub for_new: bool,
    pub for_replies: bool,
}

#[derive(Table)]
pub struct Filter {
    pub id: Id,
    #[index]
    #[person(goes)]
    pub person: String,
    pub conditions: Json<Conditions>,
    pub actions: Json<Actions>,
    pub enabled: bool,
    pub made_at: Timestamp,
}

#[derive(Table)]
#[table(unique(person, message, part))]
pub struct Shown {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub message: String,
    pub part: i32,
    pub blob: String,
    #[index]
    pub seen_at: Timestamp,
}

#[derive(Table)]
#[table(unique(person, address))]
pub struct Sender {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub address: String,
    pub category: String,
}

#[derive(Table)]
#[table(unique(person, address))]
pub struct Subscription {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub address: String,
    pub name: String,
    pub link: String,
    pub last_at: Timestamp,
    pub recent: String,
    pub at_once: Option<bool>,
}

#[derive(Table)]
#[table(unique(person, address), index(state, next_at))]
pub struct Farewell {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub address: String,
    pub link: String,
    pub state: String,
    pub attempts: i32,
    pub asked_at: Timestamp,
    pub next_at: Timestamp,
}

#[derive(Table)]
#[table(unique(person, address))]
pub struct Destination {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub address: String,
    pub code: String,
    pub tries: i32,
    pub asked_at: Timestamp,
    pub confirmed: bool,
    pub everything: bool,
    pub german: bool,
}

#[derive(Table)]
#[table(unique(person, message), index(address, person))]
pub struct Lesson {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub message: String,
    pub talk: String,
    pub address: String,
    pub words: String,
    pub spam: bool,
}

#[derive(Table)]
#[table(unique(person, address))]
pub struct Weight {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub address: String,
    pub important: bool,
}

#[derive(Table)]
#[table(unique(person, words))]
pub struct Searched {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub words: String,
}

#[derive(Table)]
pub struct Import {
    pub id: Id,
    #[index]
    #[person(goes)]
    pub person: String,
    pub name: String,
    pub blob: String,
    pub size: i64,
    pub before: i64,
    pub place: i64,
    pub last: bool,
    pub inbox: bool,
    pub label: bool,
    pub state: String,
    pub added: i64,
    pub known: i64,
    pub broken: i64,
    pub made_at: Timestamp,
    pub moved_at: Timestamp,
}

#[derive(Table)]
pub struct Leftover {
    pub id: Id,
    pub place: i64,
    pub last: i64,
    pub noted_at: Timestamp,
    pub words: bool,
    pub closing: bool,
    pub done: bool,
}

#[derive(Table)]
#[table(unique(person, address))]
pub struct Connected {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub address: String,
    pub name: String,
    pub server: String,
    pub outlet: String,
    pub login: String,
    pub state: String,
    pub trouble: String,
    pub round: i64,
    pub tries: i32,
    #[index]
    pub due_at: Timestamp,
    pub fetched_at: Option<Timestamp>,
    pub copied: bool,
    pub acquainted: bool,
    pub resting_since: Option<Timestamp>,
    pub made_at: Timestamp,
}

#[derive(Table)]
#[table(unique(mailbox, far, validity))]
pub struct FarFolder {
    pub id: Id,
    #[references(Connected, on_delete = cascade)]
    pub mailbox: i64,
    pub far: String,
    pub validity: i64,
    #[index]
    #[references(Shelf, on_delete = cascade)]
    pub shelf: i64,
    pub count: i64,
    pub next: i64,
    pub whole: bool,
    pub looked: i64,
    pub stuck: i64,
    pub stuck_times: i32,
    pub gone: bool,
}

#[derive(Table)]
#[table(unique(folder, uid))]
pub struct FarLetter {
    pub id: Id,
    #[references(FarFolder, on_delete = cascade)]
    pub folder: i64,
    pub uid: i64,
    #[index]
    pub letter: i64,
    #[index]
    pub print: String,
    pub seen: bool,
    pub flagged: bool,
    pub answered: bool,
    pub gone: bool,
}

#[derive(Table)]
pub struct Posting {
    pub id: Id,
    #[index]
    #[references(Connected, on_delete = cascade)]
    pub mailbox: i64,
    #[unique]
    pub parcel: i64,
    pub letter: i64,
    #[index]
    pub blob: String,
    pub size: i64,
    pub name: String,
    pub people: Json<Vec<String>>,
    pub state: String,
    pub round: i64,
    pub tries: i32,
    #[index]
    pub due_at: Timestamp,
    pub until: Timestamp,
}

#[derive(Table)]
#[table(unique(mailbox, round))]
pub struct Visit {
    pub id: Id,
    pub mailbox: i64,
    pub round: i64,
    #[person(goes)]
    pub person: String,
    pub server: String,
    pub until: Timestamp,
}

#[derive(Table)]
#[table(unique(mailbox, letter, kind), index(mailbox, due_at))]
pub struct Wish {
    pub id: Id,
    #[references(Connected, on_delete = cascade)]
    pub mailbox: i64,
    pub letter: i64,
    pub kind: String,
    pub value: i64,
    pub known: i64,
    pub via: i64,
    pub origins: String,
    #[index]
    pub heir: i64,
    pub version: i64,
    pub open: bool,
    pub tries: i32,
    pub due_at: Timestamp,
}

#[derive(Table)]
pub struct Inherited {
    pub id: Id,
    #[unique]
    #[person(stays)]
    pub owner: String,
    #[index]
    #[person(goes)]
    pub person: String,
    pub address: String,
}
