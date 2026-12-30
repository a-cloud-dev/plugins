use acloud::prelude::*;

#[derive(Table)]
pub struct Photo {
    pub id: Id,
    #[unique]
    pub hash: String,
    pub blob: String,
    pub media_type: String,
    pub made_at: Timestamp,
}

#[derive(Table)]
#[table(
    unique(book, uri),
    unique(book, uid),
    index(book, turn),
    index(scope, starred, first),
    index(scope, starred, last)
)]
pub struct Card {
    pub id: Id,
    #[references(AddressBook, on_delete = cascade)]
    pub book: Id,
    pub scope: i64,
    pub uri: String,
    pub uid: String,
    pub etag: String,
    pub turn: i64,
    pub private: bool,
    pub size: i32,
    pub data: String,
    pub picture_at: i32,
    pub picture_size: i32,
    pub name: String,
    pub first: String,
    pub last: String,
    pub letter_first: String,
    pub letter_last: String,
    pub company: String,
    pub department: String,
    pub job: String,
    pub email: String,
    pub phone: String,
    pub city: String,
    pub starred: bool,
    #[references(Photo)]
    #[index]
    pub photo: Option<Id>,
    pub birthday: Option<i32>,
    pub birth_year: Option<i32>,
    pub labels: Json<Vec<String>>,
    pub keys: Json<Vec<String>>,
    pub haystack: String,
    pub changed_at: Timestamp,
}

#[derive(Table)]
#[table(index(scope, key, card))]
pub struct CardKey {
    pub id: Id,
    pub scope: i64,
    #[references(Card, on_delete = cascade)]
    #[index]
    pub card: Id,
    #[index]
    pub key: String,
    pub twin: bool,
}

#[derive(Table)]
#[table(unique(scope, kind, name))]
pub struct Tally {
    pub id: Id,
    #[references(AddressBook, on_delete = cascade)]
    #[index]
    pub book: Id,
    pub scope: i64,
    pub kind: String,
    pub name: String,
    pub place: String,
    pub count: i64,
}

#[derive(Table)]
#[table(
    index(scope, at),
    index(scope, uid),
    index(scope, kind),
    index(person, at)
)]
pub struct Change {
    pub id: Id,
    #[references(AddressBook, on_delete = cascade)]
    #[index]
    pub book: Id,
    pub scope: i64,
    pub uid: String,
    pub name: String,
    pub kind: String,
    pub before: Option<String>,
    pub before_etag: String,
    #[references(Photo)]
    #[index]
    pub photo: Option<Id>,
    pub etag: String,
    #[index]
    pub step: String,
    pub action: String,
    #[person(stays)]
    pub person: String,
    #[index]
    pub at: Timestamp,
    pub undone: bool,
}

#[derive(Table)]
#[table(unique(person, name))]
pub struct Label {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub name: String,
}

#[derive(Table)]
#[table(unique(person, card))]
pub struct Hidden {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    #[index]
    pub card: Id,
}

#[derive(Table)]
#[table(unique(person, pair))]
pub struct Dismissed {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub pair: String,
}

#[derive(Table)]
pub struct Preference {
    pub id: Id,
    #[person(goes)]
    #[unique]
    pub person: String,
    pub sort: String,
    pub columns: Json<Vec<String>>,
}

#[acloud::data]
#[derive(Clone)]
pub struct Cut {
    pub place: usize,
    pub offset: usize,
}

#[derive(Table)]
pub struct Import {
    pub id: Id,
    #[person(goes)]
    #[index]
    pub person: String,
    pub name: String,
    pub blob: String,
    pub collection: String,
    pub label: String,
    pub without_alike: bool,
    pub begun: bool,
    pub looked: i64,
    pub fresh: i64,
    pub same: i64,
    pub cuts: Json<Vec<Cut>>,
    pub place: i64,
    pub total: i64,
    pub created: i64,
    pub skipped: i64,
    pub failed: Json<Vec<String>>,
    pub step: String,
    pub done: bool,
    pub made_at: Timestamp,
}

#[acloud::data]
#[derive(Clone)]
pub struct Part {
    pub blob: String,
    pub widths: Vec<usize>,
}

#[derive(Table)]
pub struct Export {
    pub id: Id,
    #[person(goes)]
    #[index]
    pub person: String,
    pub format: String,
    pub cards: Json<Vec<Id>>,
    pub place: i64,
    pub count: i64,
    pub parts: Json<Vec<Part>>,
    pub blob: String,
    pub made_at: Timestamp,
}

#[acloud::resource("view", "edit", "share")]
#[derive(Table)]
#[table(unique(owner, uri))]
pub struct AddressBook {
    pub id: Id,
    #[person(stays)]
    pub owner: String,
    pub uri: String,
    pub name: String,
    pub description: String,
    pub colour: String,
    pub usual: bool,
    pub turn: i64,
    pub floor: i64,
    pub sheets: i64,
    pub noted: i64,
    pub stalled: i64,
    pub address: String,
    pub made_at: Timestamp,
}

#[acloud::resource("view")]
#[derive(Table)]
pub struct PrivateSide {
    pub id: Id,
    #[references(AddressBook, on_delete = cascade)]
    #[unique]
    pub book: Id,
    pub ready: bool,
}

#[derive(Table)]
#[table(index(book, turn), index(book, uid))]
pub struct Gone {
    pub id: Id,
    #[references(AddressBook, on_delete = cascade)]
    pub book: Id,
    pub uri: String,
    pub uid: String,
    pub card: Option<Id>,
    pub private: bool,
    pub turn: i64,
    #[index]
    pub at: Timestamp,
}

#[derive(Table)]
#[table(unique(person, address))]
pub struct Reached {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub address: String,
    pub name: String,
    pub count: i64,
    pub last: Timestamp,
}

#[derive(Table)]
#[table(unique(person, address))]
pub struct Heard {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub address: String,
    pub numbers: Json<Vec<(String, String)>>,
}
