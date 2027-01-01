use acloud::prelude::*;

use crate::mime::Part;
use crate::proof::Proof;

#[derive(Table)]
#[table(unique(domain, local))]
pub struct Address {
    pub id: Id,
    pub domain: String,
    pub local: String,
    #[index]
    #[person(goes)]
    pub person: String,
    pub main: bool,
}

#[derive(Table)]
pub struct Ledger {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
    pub seq: i64,
}

#[derive(Table)]
#[table(unique(person, name))]
pub struct Shelf {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub name: String,
    pub kind: String,
    pub validity: i64,
    pub next_uid: i64,
    pub seq: i64,
    pub total: i64,
    pub unread: i64,
}

#[derive(Table)]
#[table(index(person, seq))]
pub struct Talk {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub seq: i64,
}

#[derive(Table)]
#[table(unique(person, clue))]
pub struct Clue {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub clue: String,
    #[index]
    #[references(Talk, on_delete = cascade)]
    pub talk: i64,
}

#[data]
#[derive(Clone, PartialEq, Eq)]
pub struct Enclosed {
    pub index: u32,
    pub name: String,
}

#[derive(Table)]
#[table(unique(person, delivery), index(person, topic, arrived_at))]
pub struct Letter {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    #[index]
    #[references(Talk)]
    pub talk: i64,
    #[index]
    pub blob: String,
    pub size: i64,
    pub arrived_at: Timestamp,
    pub subject: String,
    pub topic: String,
    #[person(stays)]
    pub sender: String,
    pub address: String,
    pub recipients: String,
    pub copies: String,
    pub files: bool,
    pub preview: String,
    pub delivery: Option<String>,
    pub shape: Json<Part>,
    pub proof: Option<Json<Proof>>,
    pub enclosed: Option<Json<Vec<Enclosed>>>,
    pub way_out: Option<String>,
}

#[derive(Table)]
#[table(unique(folder, uid), index(folder, seq))]
pub struct Slot {
    pub id: Id,
    #[references(Shelf, on_delete = cascade)]
    pub folder: i64,
    pub uid: i64,
    #[index]
    #[references(Letter)]
    pub letter: i64,
    pub seq: i64,
    pub seen: bool,
    pub answered: bool,
    pub flagged: bool,
    pub deleted: bool,
    pub draft: bool,
    pub keywords: Json<Vec<String>>,
    pub since: Timestamp,
}

#[derive(Table)]
#[table(unique(talk, folder), index(person, folder, latest_at, talk))]
pub struct Head {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub folder: i64,
    pub talk: i64,
    pub latest_at: Timestamp,
    pub letters: i64,
    pub unread: i64,
    pub starred: bool,
}

#[derive(Table)]
#[table(
    unique(talk, folder, keyword),
    index(person, folder, keyword, latest_at, talk)
)]
pub struct Tag {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub folder: i64,
    pub talk: i64,
    pub keyword: String,
    pub latest_at: Timestamp,
}

#[derive(Table)]
#[table(index(folder, seq))]
pub struct Expunged {
    pub id: Id,
    #[references(Shelf, on_delete = cascade)]
    pub folder: i64,
    pub uid: i64,
    pub seq: i64,
}

#[derive(Table)]
pub struct Rule {
    pub id: Id,
    #[index]
    #[person(goes)]
    pub person: String,
    pub look: String,
    pub contains: String,
    pub act: String,
    #[references(Shelf, on_delete = cascade)]
    pub target: Option<i64>,
    pub enabled: bool,
}

#[derive(Table)]
pub struct Loose {
    pub id: Id,
    #[unique]
    pub blob: String,
    #[index]
    pub since: Timestamp,
}

#[derive(Table)]
#[table(unique(person, key))]
pub struct Parcel {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub key: String,
    #[index]
    pub letter: i64,
    pub answers: Option<i64>,
    #[person(goes)]
    pub sender: String,
    pub subject: String,
    pub people: Json<Vec<Reached>>,
    pub state: String,
    pub error: String,
    pub german: bool,
    #[index]
    pub send_at: Timestamp,
}

#[derive(Table)]
pub struct Errand {
    pub id: Id,
    #[index]
    #[person(goes)]
    pub person: String,
    pub parcel: Option<i64>,
    #[person(goes)]
    pub sender: String,
    pub domain: String,
    pub people: Json<Vec<String>>,
    pub blob: String,
    pub size: i64,
    pub attempts: i32,
    #[index]
    pub next_at: Timestamp,
    pub until: Timestamp,
    pub said: String,
    pub german: bool,
    pub seal: Option<String>,
}

#[derive(Table)]
#[table(unique(person, day))]
pub struct Posted {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub day: i64,
    pub count: i64,
}

#[data]
#[derive(Clone)]
pub struct Reached {
    pub address: String,
    pub status: String,
    pub detail: String,
}

#[derive(Table)]
pub struct Manner {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
    pub absence: Json<Absence>,
    pub signature: String,
}

#[data]
#[derive(Clone, Default)]
pub struct Absence {
    pub enabled: bool,
    pub subject: String,
    pub text: String,
    pub start: Option<Timestamp>,
    pub end: Option<Timestamp>,
    #[serde(default)]
    pub known: bool,
}

#[derive(Table)]
#[table(unique(person, address))]
pub struct Replied {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub address: String,
    #[index]
    pub at: Timestamp,
}
