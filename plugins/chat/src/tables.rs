use acloud::prelude::*;

#[derive(Table)]
pub struct Profile {
    pub id: Id,
    #[unique]
    pub person: String,
    pub emoji: String,
    pub words: String,
    pub until: Option<Timestamp>,
    pub away: bool,
}

#[derive(Table)]
pub struct Shelf {
    pub id: Id,
    #[index]
    pub person: String,
    pub name: String,
    pub position: i32,
}

#[derive(Table)]
#[table(unique(person, room))]
pub struct Placement {
    pub id: Id,
    pub person: String,
    pub room: String,
    pub starred: bool,
    #[references(Shelf, on_delete = cascade)]
    pub shelf: Option<Id>,
    pub unread_from: Option<String>,
}

#[acloud::resource("view", "share")]
#[derive(Table)]
#[table(unique(person, event), index(person, state))]
pub struct Saved {
    pub id: Id,
    pub person: String,
    pub room: String,
    pub event: String,
    pub words: String,
    pub state: String,
    pub remind_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

#[derive(Table)]
#[table(unique(room, event))]
pub struct Pin {
    pub id: Id,
    pub room: String,
    pub event: String,
    pub person: String,
    pub created_at: Timestamp,
}

#[derive(Table)]
pub struct Bookmark {
    pub id: Id,
    #[index]
    pub room: String,
    pub title: String,
    pub address: String,
}

#[derive(Table)]
#[table(unique(person, event), index(person, following))]
pub struct Follow {
    pub id: Id,
    pub person: String,
    pub room: String,
    pub event: String,
    pub following: bool,
    pub seen: i64,
    pub touched_at: Timestamp,
}

#[derive(Table)]
#[table(unique(person, room, thread))]
pub struct Draft {
    pub id: Id,
    pub person: String,
    pub room: String,
    pub thread: String,
    pub text: String,
    pub changed_at: Timestamp,
}

#[derive(Table)]
pub struct Channel {
    pub id: Id,
    #[unique]
    pub room: String,
    pub name: String,
    pub topic: String,
    pub listed: bool,
    pub gathering: bool,
    pub person: String,
    pub changed_at: Timestamp,
}

#[derive(Table)]
#[table(unique(room, person))]
pub struct Wish {
    pub id: Id,
    pub room: String,
    pub person: String,
    pub name: String,
    pub created_at: Timestamp,
}

#[derive(Table)]
pub struct MediaCopy {
    pub id: Id,
    #[unique]
    pub address: String,
    pub blob: Json<acloud::blobs::Blob>,
    #[index]
    pub made_at: Timestamp,
}
