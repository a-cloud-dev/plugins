use acloud::prelude::*;

#[derive(Table)]
#[table(unique(collection, view))]
pub struct Mirror {
    pub id: Id,
    pub collection: String,
    pub view: String,
    pub token: String,
    pub complete: bool,
    pub round: i32,
    #[index]
    pub seen_at: Timestamp,
}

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
    unique(mirror, uid),
    index(mirror, starred, first),
    index(mirror, starred, last)
)]
pub struct Card {
    pub id: Id,
    #[references(Mirror, on_delete = cascade)]
    pub mirror: Id,
    pub uid: String,
    pub etag: String,
    pub round: i32,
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
    pub updated_at: Timestamp,
}

#[derive(Table)]
#[table(index(mirror, key, card))]
pub struct CardKey {
    pub id: Id,
    pub mirror: Id,
    #[references(Card, on_delete = cascade)]
    #[index]
    pub card: Id,
    pub key: String,
}

#[derive(Table)]
pub struct Tally {
    pub id: Id,
    #[references(Mirror, on_delete = cascade)]
    #[index]
    pub mirror: Id,
    pub kind: String,
    pub name: String,
    pub place: String,
    pub count: i64,
}

#[derive(Table)]
pub struct CardText {
    pub id: Id,
    #[references(Card, on_delete = cascade)]
    #[unique]
    pub card: Id,
    pub data: String,
}

#[derive(Table)]
#[table(index(mirror, at), index(person, at))]
pub struct Change {
    pub id: Id,
    #[references(Mirror, on_delete = cascade)]
    pub mirror: Id,
    #[index]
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
    pub person: String,
    pub at: Timestamp,
    pub undone: bool,
}

#[derive(Table)]
#[table(unique(person, name))]
pub struct Label {
    pub id: Id,
    pub person: String,
    pub name: String,
}

#[derive(Table)]
#[table(unique(person, card))]
pub struct Hidden {
    pub id: Id,
    pub person: String,
    #[references(Card, on_delete = cascade)]
    #[index]
    pub card: Id,
}

#[derive(Table)]
#[table(unique(person, pair))]
pub struct Dismissed {
    pub id: Id,
    pub person: String,
    pub pair: String,
}

#[derive(Table)]
pub struct Preference {
    pub id: Id,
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
    #[index]
    pub person: String,
    pub name: String,
    pub blob: String,
    pub collection: String,
    pub label: String,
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
    pub owner: String,
    pub uri: String,
    pub name: String,
    pub description: String,
    pub colour: String,
    pub usual: bool,
    pub turn: i64,
    pub floor: i64,
    pub sheets: i64,
    pub made_at: Timestamp,
}

#[derive(Table)]
#[table(unique(book, uri), unique(book, uid), index(book, turn))]
pub struct Sheet {
    pub id: Id,
    #[references(AddressBook, on_delete = cascade)]
    pub book: Id,
    pub uri: String,
    pub uid: String,
    pub etag: String,
    pub private: bool,
    pub size: i32,
    pub data: String,
    pub turn: i64,
    pub changed_at: Timestamp,
}

#[derive(Table)]
#[table(index(book, turn))]
pub struct Gone {
    pub id: Id,
    #[references(AddressBook, on_delete = cascade)]
    pub book: Id,
    pub uri: String,
    pub uid: String,
    pub turn: i64,
    #[index]
    pub at: Timestamp,
}
