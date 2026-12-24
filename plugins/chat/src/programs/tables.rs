use acloud::prelude::*;
use acloud::serde_json::Value;

#[derive(Table)]
pub struct Reader {
    pub id: Id,
    #[unique]
    pub person: String,
    pub revision: i64,
    pub note: i64,
}

#[derive(Table)]
#[table(unique(person, room, kind), index(person, revision))]
pub struct Keepsake {
    pub id: Id,
    pub person: String,
    pub room: String,
    pub kind: String,
    pub value: Json<Value>,
    pub revision: i64,
}

#[derive(Table)]
pub struct Brought {
    pub id: Id,
    #[unique]
    pub blob: String,
    pub person: String,
    pub at: Timestamp,
}

#[derive(Table)]
#[table(unique(person, device, number))]
pub struct Waypoint {
    pub id: Id,
    pub person: String,
    pub device: String,
    pub number: i64,
    pub marks: Json<Value>,
}
