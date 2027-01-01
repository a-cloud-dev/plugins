use acloud::prelude::*;

#[derive(Table)]
pub struct Profile {
    pub id: Id,
    #[person(goes)]
    #[unique]
    pub person: String,
    pub emoji: String,
    pub words: String,
    pub until: Option<Timestamp>,
    pub presence: String,
}

#[derive(Table)]
pub struct Pulse {
    pub id: Id,
    #[person(goes)]
    #[unique]
    pub person: String,
    pub seen_at: Timestamp,
    pub active_at: Timestamp,
}

#[derive(Table)]
#[table(unique(person, room))]
pub struct Lookout {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub room: String,
    #[person(goes)]
    #[index]
    pub other: String,
}

#[derive(Table)]
pub struct Shelf {
    pub id: Id,
    #[person(goes)]
    #[index]
    pub person: String,
    pub name: String,
    pub position: i32,
}

#[derive(Table)]
#[table(unique(person, room))]
pub struct Placement {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub room: String,
    pub starred: bool,
    pub muted: bool,
    #[references(Shelf, on_delete = cascade)]
    pub shelf: Option<Id>,
    pub unread_from: Option<String>,
    pub hidden_at: Option<String>,
}

#[derive(Table)]
pub struct Urgency {
    pub id: Id,
    #[unique]
    pub event: String,
    #[index]
    pub room: String,
    pub level: String,
}

#[acloud::resource("view", "share")]
#[derive(Table)]
pub struct Alarm {
    pub id: Id,
    #[unique]
    pub event: String,
    pub room: String,
    pub name: String,
    pub rounds: i32,
}

#[derive(Table)]
#[table(unique(alarm, person), index(person, room))]
pub struct Unheard {
    pub id: Id,
    #[references(Alarm, on_delete = cascade)]
    pub alarm: Id,
    pub room: String,
    #[person(goes)]
    pub person: String,
}

#[acloud::resource("view", "share")]
#[derive(Table)]
#[table(unique(person, event), index(person, state))]
pub struct Saved {
    pub id: Id,
    #[person(goes)]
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
    #[person(stays)]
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
    #[person(goes)]
    pub person: String,
    pub room: String,
    #[index]
    pub event: String,
    pub following: bool,
    pub seen: i64,
    pub touched_at: Timestamp,
}

#[derive(Table)]
#[table(unique(person, room, thread))]
pub struct Draft {
    pub id: Id,
    #[person(goes)]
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
    #[index]
    pub team: Option<Id>,
    pub general: bool,
    pub posts: bool,
    #[person(stays)]
    pub person: String,
    pub changed_at: Timestamp,
}

#[derive(Table)]
#[table(unique(room, person))]
pub struct Wish {
    pub id: Id,
    pub room: String,
    #[person(goes)]
    pub person: String,
    pub name: String,
    pub created_at: Timestamp,
}

#[derive(Table)]
pub struct Team {
    pub id: Id,
    pub name: String,
    pub about: String,
    pub shut: bool,
    pub created_at: Timestamp,
}

#[derive(Table)]
#[table(unique(team, person))]
pub struct Teammate {
    pub id: Id,
    #[references(Team, on_delete = cascade)]
    pub team: Id,
    #[person(goes)]
    #[index]
    pub person: String,
    pub name: String,
    pub owner: bool,
}

#[derive(Table)]
#[table(unique(person, event, kind, by, sign), index(person, at))]
pub struct Notice {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub room: String,
    pub event: String,
    pub root: Option<String>,
    pub kind: String,
    #[person(stays)]
    pub by: String,
    pub name: String,
    pub sign: String,
    pub words: String,
    pub at: Timestamp,
    pub seen: bool,
}

#[derive(Table)]
pub struct Meeting {
    pub id: Id,
    #[unique]
    pub code: String,
    #[unique]
    pub room: String,
    #[unique]
    pub uid: String,
    pub title: String,
    #[person(stays)]
    pub person: String,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    pub created_at: Timestamp,
}

#[acloud::resource("view", "share")]
#[derive(Table)]
pub struct Call {
    pub id: Id,
    #[index]
    pub room: String,
    pub video: bool,
    #[person(stays)]
    pub person: String,
    pub name: String,
    pub title: String,
    pub started_at: Timestamp,
    pub touched_at: Timestamp,
    pub ended_at: Option<Timestamp>,
}

#[derive(Table)]
#[table(unique(call, person))]
pub struct Seat {
    pub id: Id,
    #[references(Call, on_delete = cascade)]
    pub call: Id,
    #[person(goes)]
    #[index]
    pub person: String,
    pub name: String,
    pub state: String,
    pub here: bool,
    pub touched_at: Timestamp,
}

#[derive(Table)]
pub struct Poll {
    pub id: Id,
    #[unique]
    pub event: String,
    #[index]
    pub room: String,
    #[person(stays)]
    pub person: String,
    pub question: String,
    pub options: Json<Vec<String>>,
    pub many: bool,
    pub named: bool,
    pub closed: bool,
}

#[derive(Table)]
#[table(unique(poll, person, choice))]
pub struct Vote {
    pub id: Id,
    pub poll: Id,
    #[person(stays)]
    pub person: String,
    pub choice: i32,
}

#[derive(Table)]
pub struct Origin {
    pub id: Id,
    #[unique]
    pub event: String,
    #[index]
    pub room: String,
    pub from_room: String,
    pub from_event: String,
    pub from_thread: Option<String>,
}

#[derive(Table)]
#[table(unique(team, name))]
pub struct Tag {
    pub id: Id,
    #[references(Team, on_delete = cascade)]
    pub team: Id,
    pub name: String,
}

#[derive(Table)]
#[table(unique(tag, mate))]
pub struct Tagged {
    pub id: Id,
    #[references(Tag, on_delete = cascade)]
    pub tag: Id,
    #[references(Teammate, on_delete = cascade)]
    pub mate: Id,
}
