use acloud::prelude::*;

#[acloud::resource("busy", "view", "edit", "share", to_see = "busy")]
#[derive(Table, Clone)]
#[table(unique(owner, name))]
pub struct Calendar {
    pub id: Id,
    #[person(stays)]
    pub owner: String,
    pub name: String,
    pub title: String,
    pub description: String,
    pub color: String,
    pub timezone: String,
    pub components: Json<Vec<String>>,
    pub seq: i64,
    pub forgotten: i64,
    pub offered: bool,
    pub fed: bool,
}

#[acloud::resource("view", "share")]
pub struct CalendarDetails;

#[acloud::resource("view")]
pub struct CalendarOwn;

#[derive(Table)]
pub struct Searched {
    pub id: Id,
    #[references(Calendar, on_delete = cascade)]
    #[unique]
    pub calendar: Id,
    pub seq: i64,
    pub event: i64,
    pub gone: i64,
    pub gone_name: String,
}

#[derive(Table, Clone)]
pub struct Feed {
    pub id: Id,
    #[references(Calendar, on_delete = cascade)]
    #[unique]
    pub calendar: Id,
    pub address: String,
    pub language: String,
    pub body: String,
    pub place: i32,
    pub failed: String,
    pub read: i64,
    #[index]
    pub due: i64,
}

#[derive(Table)]
#[table(unique(calendar, grantee))]
pub struct Orphan {
    pub id: Id,
    #[references(Calendar, on_delete = cascade)]
    pub calendar: Id,
    #[index]
    #[person(goes)]
    pub grantee: String,
}

#[derive(Table)]
#[table(unique(person, calendar))]
pub struct Listed {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    #[references(Calendar, on_delete = cascade)]
    pub calendar: Id,
}

#[derive(Table)]
#[table(unique(person, calendar))]
pub struct Watch {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    #[references(Calendar, on_delete = cascade)]
    #[index]
    pub calendar: Id,
    pub added: bool,
    pub changed: bool,
    pub removed: bool,
    pub answered: bool,
}

#[derive(Table)]
#[table(
    unique(calendar, name),
    unique(calendar, uid),
    index(calendar, ends, starts),
    index(calendar, seq)
)]
pub struct Event {
    pub id: Id,
    #[references(Calendar, on_delete = cascade)]
    pub calendar: Id,
    pub name: String,
    pub uid: String,
    pub kind: String,
    pub class: String,
    pub title: String,
    pub starts: i64,
    pub ends: i64,
    pub repeats: bool,
    pub floats: bool,
    pub size: i32,
    pub seq: i64,
    pub changed: i64,
    #[index]
    pub rings: i64,
    pub data: String,
    pub own: String,
    pub words: String,
    #[index]
    pub reading: i32,
}

#[derive(Table)]
#[table(unique(calendar, name), index(calendar, seq))]
pub struct Gone {
    pub id: Id,
    #[references(Calendar, on_delete = cascade)]
    pub calendar: Id,
    pub name: String,
    pub seq: i64,
    pub at: i64,
}

#[derive(Table)]
#[table(index(calendar, uid))]
pub struct Trash {
    pub id: Id,
    #[references(Calendar, on_delete = cascade)]
    pub calendar: Id,
    pub uid: String,
    pub class: String,
    pub size: i32,
    pub data: String,
    #[index]
    pub at: i64,
}

#[derive(Table)]
#[table(unique(person, name))]
pub struct Message {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub name: String,
    pub method: String,
    pub uid: String,
    pub data: String,
    pub at: i64,
}

#[derive(Table)]
pub struct Attached {
    pub id: Id,
    #[unique]
    pub key: String,
    #[person(stays)]
    pub person: String,
    pub blob: String,
    pub name: String,
    #[index]
    pub looked: i64,
}
