use acloud::prelude::*;

use crate::mime::Part;

#[derive(Table)]
pub struct Domain {
    pub id: Id,
    #[unique]
    pub name: String,
    pub enabled: bool,
}

#[derive(Table)]
#[table(unique(domain, local))]
pub struct Address {
    pub id: Id,
    #[references(Domain, on_delete = cascade)]
    pub domain: i64,
    pub local: String,
    #[index]
    pub person: String,
    pub main: bool,
}

#[derive(Table)]
pub struct Ledger {
    pub id: Id,
    #[unique]
    pub person: String,
    pub seq: i64,
}

#[derive(Table)]
#[table(unique(person, name))]
pub struct Shelf {
    pub id: Id,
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
    pub person: String,
    pub seq: i64,
}

#[derive(Table)]
#[table(unique(person, clue))]
pub struct Clue {
    pub id: Id,
    pub person: String,
    pub clue: String,
    #[index]
    #[references(Talk, on_delete = cascade)]
    pub talk: i64,
}

#[derive(Table)]
#[table(unique(person, delivery), index(person, topic, arrived_at))]
pub struct Letter {
    pub id: Id,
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
    pub sender: String,
    pub address: String,
    pub recipients: String,
    pub copies: String,
    pub files: bool,
    pub preview: String,
    pub delivery: Option<String>,
    pub shape: Json<Part>,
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
}

#[derive(Table)]
#[table(unique(talk, folder), index(person, folder, latest_at, talk))]
pub struct Head {
    pub id: Id,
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
