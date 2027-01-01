use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::Value;

#[derive(Table)]
pub struct Reader {
    pub id: Id,
    #[person(goes)]
    #[unique]
    pub person: String,
    pub revision: i64,
    pub note: i64,
    pub ring: i64,
    pub post: i64,
}

#[derive(Table)]
#[table(unique(person, room, kind), index(person, revision))]
pub struct Keepsake {
    pub id: Id,
    #[person(goes)]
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
    #[person(stays)]
    pub person: String,
    pub at: Timestamp,
    #[index]
    pub event: Option<String>,
    pub file: Option<Json<Blob>>,
}

#[derive(Table)]
#[table(unique(person, device, number))]
pub struct Waypoint {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub device: String,
    pub number: i64,
    pub marks: Json<Value>,
}

#[derive(Table)]
#[table(unique(person, device))]
pub struct Lock {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub device: String,
    pub keys: Json<Value>,
}

#[derive(Table)]
#[table(unique(person, kind))]
pub struct Signet {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub kind: String,
    pub keys: Json<Value>,
}

#[derive(Table)]
#[table(unique(person, target, signer, key))]
pub struct Signed {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub target: String,
    #[person(goes)]
    pub signer: String,
    pub key: String,
    pub value: String,
}

#[derive(Table)]
#[table(unique(person, device, algorithm, name))]
pub struct Spare {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub device: String,
    pub algorithm: String,
    pub name: String,
    pub value: Json<Value>,
    pub lasting: bool,
    pub used: bool,
}

#[derive(Table)]
#[table(unique(person, device, claimer))]
pub struct Claimed {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub device: String,
    #[person(goes)]
    pub claimer: String,
    pub count: i64,
    #[index]
    pub at: Timestamp,
}

#[derive(Table)]
#[table(unique(person, device, number))]
pub struct Posted {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub device: String,
    pub number: i64,
    #[person(stays)]
    pub sender: String,
    pub kind: String,
    pub value: Json<Value>,
    #[index]
    pub at: Timestamp,
}

#[derive(Table)]
#[table(unique(person, version))]
pub struct Vault {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub version: i64,
    pub algorithm: String,
    pub auth: Json<Value>,
    pub etag: i64,
    pub gone: bool,
}

#[derive(Table)]
#[table(unique(person, version, room, session))]
pub struct Deposit {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub version: i64,
    pub room: String,
    pub session: String,
    pub first: i64,
    pub forwarded: i64,
    pub verified: bool,
    pub value: Json<Value>,
}
