use acloud::prelude::*;

use crate::roaming::Frame;

#[derive(Table)]
#[table(unique(person, folder))]
pub struct Source {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    #[index]
    pub folder: String,
    pub name: String,
    pub round: i64,
    #[index]
    pub again: Option<Timestamp>,
    pub walked: bool,
    pub gone: Option<Timestamp>,
    pub used: Option<Timestamp>,
    pub begun: Option<Timestamp>,
}

#[derive(Table)]
pub struct Walk {
    pub id: Id,
    #[references(Source, on_delete = cascade)]
    #[index]
    pub source: Id,
    pub folder: String,
    pub after: Option<String>,
    pub round: i64,
    #[index]
    pub due: Timestamp,
}

#[derive(Table)]
#[table(
    unique(person, file),
    index(person, archived, taken, id),
    index(state, due)
)]
pub struct Photo {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    #[index]
    pub file: String,
    pub version: String,
    pub name: String,
    pub media_type: String,
    #[index]
    pub size: i64,
    pub state: String,
    pub tries: i32,
    pub due: Timestamp,
    pub taken: i64,
    pub width: i32,
    pub height: i32,
    pub seconds: i32,
    pub camera: String,
    pub lens: String,
    pub exposure: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub title: String,
    pub place: String,
    pub place_de: String,
    pub words: String,
    pub glance: String,
    pub favourite: bool,
    pub archived: bool,
    pub single: bool,
    pub gone: Option<Timestamp>,
    pub compared: bool,
    pub print: Vec<u8>,
    pub sum: String,
}

#[derive(Table)]
pub struct Audit {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
    pub after: i64,
    pub due: Timestamp,
}

#[derive(Table)]
#[table(unique(one, other))]
pub struct Parted {
    pub id: Id,
    #[references(Photo, on_delete = cascade)]
    pub one: Id,
    #[references(Photo, on_delete = cascade)]
    #[index]
    pub other: Id,
}

#[derive(Table)]
#[table(unique(photo, source))]
pub struct Within {
    pub id: Id,
    #[references(Photo, on_delete = cascade)]
    pub photo: Id,
    #[references(Source, on_delete = cascade)]
    #[index]
    pub source: Id,
    pub round: i64,
}

#[acloud::resource("view", "edit", "share")]
#[derive(Table)]
pub struct Album {
    pub id: Id,
    #[person(stays)]
    pub owner: String,
    pub name: String,
}

#[derive(Table)]
#[table(unique(album, photo))]
pub struct Kept {
    pub id: Id,
    #[references(Album, on_delete = cascade)]
    pub album: Id,
    #[references(Photo, on_delete = cascade)]
    #[index]
    pub photo: Id,
}

#[derive(Table)]
#[table(unique(person, view))]
pub struct Sight {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub view: String,
    pub touched: Timestamp,
    pub start: i64,
    pub most: i64,
    pub whole: Json<Vec<i64>>,
    pub album: Option<i64>,
    pub frame: Option<Json<Frame>>,
}

#[derive(Table)]
pub struct Consent {
    pub id: Id,
    #[person(goes)]
    #[unique]
    pub person: String,
    pub since: Timestamp,
    pub zone: String,
    pub last: i64,
}

#[derive(Table)]
#[table(index(due, id))]
pub struct Looked {
    pub id: Id,
    #[references(Photo, on_delete = cascade)]
    #[unique]
    pub photo: Id,
    pub version: String,
    pub tries: i32,
    pub due: Option<Timestamp>,
}

#[derive(Table)]
pub struct Someone {
    pub id: Id,
    #[person(goes)]
    #[index]
    pub owner: String,
    pub name: String,
    pub hidden: bool,
    pub count: i64,
    pub middle: Vec<u8>,
}

#[derive(Table)]
#[table(unique(one, other))]
pub struct Apart {
    pub id: Id,
    #[references(Someone, on_delete = cascade)]
    pub one: Id,
    #[references(Someone, on_delete = cascade)]
    #[index]
    pub other: Id,
}

#[derive(Table)]
pub struct Face {
    pub id: Id,
    #[references(Photo, on_delete = cascade)]
    #[index]
    pub photo: Id,
    #[references(Someone, on_delete = cascade)]
    #[index]
    pub someone: Id,
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub traits: Vec<u8>,
}
