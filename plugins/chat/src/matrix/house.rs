use std::collections::BTreeMap;

use acloud::serde_json::Value;

use super::wire::{Answered, Carried};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub person: Person,
    pub device: String,
}

pub struct Signed {
    pub session: Session,
    pub token: String,
}

#[derive(Clone, Debug)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub seen: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notify {
    Everything,
    Mentions,
    Nothing,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standing {
    Invited,
    Joined,
}

#[derive(Clone, Debug)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub topic: String,
    pub direct: bool,
    pub past: bool,
    pub least: i32,
    pub made_by: String,
    pub made_at: i64,
    pub standing: Standing,
    pub last: i64,
    pub heard: i64,
    pub read: i64,
    pub unread: u32,
    pub mentions: u32,
    pub typing: Vec<String>,
    pub notify: Notify,
    pub sealed: bool,
}

#[derive(Clone, Debug)]
pub struct Member {
    pub person: Person,
    pub standing: Standing,
    pub power: i32,
    pub at: i64,
}

#[derive(Clone, Debug)]
pub struct File {
    pub id: String,
    pub name: String,
    pub media_type: String,
    pub size: u64,
}

#[derive(Clone, Debug)]
pub struct Removed {
    pub event: String,
    pub person: String,
    pub at: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Was {
    Message,
    Reaction,
    Sealed,
}

#[derive(Clone, Debug)]
pub enum What {
    Text { text: String, emote: bool },
    File { file: File, caption: String },
    Edit { about: String, text: String },
    Reaction { about: String, sign: String },
    Removal { about: String },
    Member { whom: Person, state: String },
    Power,
    Name(String),
    Topic(String),
    Sealed(Value),
    Sealing,
    Gone { was: Was, by: Removed },
}

#[derive(Clone, Debug)]
pub struct Said {
    pub position: i64,
    pub event: String,
    pub person: String,
    pub at: i64,
    pub what: What,
    pub root: Option<String>,
    pub quoted: Option<String>,
    pub mentions: Vec<String>,
    pub transaction: Option<String>,
}

pub struct Page {
    pub said: Vec<Said>,
    pub more: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    Any,
    Reaction,
    Edit,
    Answer,
}

pub struct Thread {
    pub root: Said,
    pub latest: Said,
    pub count: u32,
    pub mine: bool,
}

pub struct Receipt {
    pub person: String,
    pub event: String,
    pub at: i64,
}

#[derive(Clone, Debug, Default)]
pub struct Wanted {
    pub name: String,
    pub topic: String,
    pub people: Vec<String>,
    pub direct: bool,
    pub past: bool,
    pub sealed: bool,
}

#[derive(Clone, Debug)]
pub enum Words {
    Text { text: String, emote: bool },
    File { id: String, caption: String },
    Sealed(Value),
}

#[derive(Clone, Debug)]
pub struct Letter {
    pub words: Words,
    pub root: Option<String>,
    pub quoted: Option<String>,
    pub about: Option<String>,
    pub mentions: Vec<String>,
}

#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub backward: bool,
    pub from: Option<i64>,
    pub limit: u32,
}

pub struct Kept {
    pub room: Option<String>,
    pub kind: String,
    pub value: Value,
}

pub struct Status {
    pub presence: String,
    pub words: String,
}

#[derive(Clone, Debug)]
pub struct OneTime {
    pub algorithm: String,
    pub id: String,
    pub value: Value,
}

#[derive(Clone, Debug)]
pub struct Signature {
    pub person: String,
    pub target: String,
    pub signer: String,
    pub key: String,
    pub value: String,
}

#[derive(Clone, Debug, Default)]
pub struct Ring {
    pub person: String,
    pub devices: BTreeMap<String, Value>,
    pub crossing: BTreeMap<String, Value>,
    pub signatures: Vec<Signature>,
}

#[derive(Clone, Debug)]
pub struct Posted {
    pub person: String,
    pub device: String,
    pub content: Value,
}

#[derive(Clone, Debug)]
pub struct Waiting {
    pub number: i64,
    pub sender: String,
    pub kind: String,
    pub content: Value,
}

#[derive(Clone, Debug)]
pub struct Vault {
    pub version: i64,
    pub algorithm: String,
    pub auth: Value,
    pub etag: i64,
    pub count: i64,
}

#[derive(Clone, Debug)]
pub struct Deposit {
    pub room: String,
    pub session: String,
    pub first: i64,
    pub forwarded: i64,
    pub verified: bool,
    pub data: Value,
}

pub type Place<'a> = (Option<&'a str>, Option<&'a str>);
pub type Counts = (BTreeMap<String, i64>, Vec<String>);

pub trait People {
    fn server(&self) -> String;
    fn address(&self) -> String;
    fn session(&self) -> Option<Session>;
    fn sign_in(&self, name: &str, password: &str, device: (&str, &str)) -> Answered<Signed>;
    fn sign_out(&self, everywhere: bool) -> Answered<()>;
    fn devices(&self) -> Answered<Vec<Device>>;
    fn person(&self, person: &str) -> Answered<Option<Person>>;
    fn people(&self, words: &str, limit: u32) -> Answered<Vec<Person>>;
    fn status(&self, person: &str) -> Answered<Status>;
    fn set_status(&self, status: &Status) -> Answered<()>;
}

pub trait Halls {
    fn rooms(&self) -> Answered<Vec<Room>>;
    fn room(&self, room: &str) -> Answered<Room>;
    fn members(&self, room: &str) -> Answered<Vec<Member>>;
    fn receipts(&self, room: &str) -> Answered<Vec<Receipt>>;
    fn parting(&self, room: &str) -> Answered<Option<Said>>;
    fn create(&self, wanted: &Wanted) -> Answered<String>;
    fn join(&self, room: &str) -> Answered<()>;
    fn leave(&self, room: &str) -> Answered<()>;
    fn invite(&self, room: &str, person: &str) -> Answered<()>;
    fn remove(&self, room: &str, person: &str) -> Answered<()>;
    fn set_name(&self, room: &str, name: &str) -> Answered<String>;
    fn set_topic(&self, room: &str, topic: &str) -> Answered<String>;
    fn seal(&self, room: &str) -> Answered<String>;
    fn set_power(&self, room: &str, person: &str, power: i32) -> Answered<()>;
    fn set_notify(&self, room: &str, notify: Notify) -> Answered<()>;
}

pub trait Log {
    fn page(&self, room: &str, span: Span) -> Answered<Page>;
    fn said(&self, room: &str, event: &str) -> Answered<Said>;
    fn related(&self, room: &str, event: &str, kind: Relation, span: Span) -> Answered<Page>;
    fn threads(&self, room: &str, span: Span) -> Answered<(Vec<Thread>, bool)>;
    fn send(&self, room: &str, letter: &Letter, transaction: &str) -> Answered<String>;
    fn edit(&self, room: &str, event: &str, text: &str, transaction: &str) -> Answered<String>;
    fn react(&self, room: &str, event: &str, sign: &str, transaction: &str) -> Answered<String>;
    fn redact(&self, room: &str, event: &str, transaction: &str) -> Answered<String>;
    fn read(&self, room: &str, event: &str, shown: bool) -> Answered<()>;
    fn typing(&self, room: &str, on: bool) -> Answered<()>;
}

pub trait Keeping {
    fn kept(&self, room: Option<&str>, kind: &str) -> Answered<Option<Value>>;
    fn keep(&self, room: Option<&str>, kind: &str, value: &Value) -> Answered<()>;
    fn kept_since(&self, revision: i64) -> Answered<(i64, Vec<Kept>)>;
    fn recall(&self, lane: &str, mark: &str) -> Answered<Option<Value>>;
    fn note(&self, lane: &str, marks: &Value) -> Answered<String>;
    fn store(&self, name: &str, media_type: &str, body: &Carried) -> Answered<String>;
    fn file(&self, id: &str) -> Answered<(File, Carried)>;
    fn largest(&self) -> u64;
}

pub trait Keys {
    fn rings(&self, people: &[String]) -> Answered<Vec<Ring>>;
    fn near(&self) -> Answered<BTreeMap<String, i64>>;
    fn set_device(&self, keys: &Value) -> Answered<()>;
    fn set_crossing(&self, kind: &str, key: &Value) -> Answered<()>;
    fn confirm(&self, password: &str) -> Answered<bool>;
    fn sign(&self, signatures: &[Signature]) -> Answered<()>;
    fn bring_keys(&self, keys: &[OneTime], spare: bool) -> Answered<()>;
    fn key_counts(&self) -> Answered<Counts>;
    fn claim(&self, person: &str, device: &str, algorithm: &str) -> Answered<Option<OneTime>>;
    fn post(&self, kind: &str, posted: &[Posted]) -> Answered<()>;
    fn waiting(&self) -> Answered<Vec<Waiting>>;
    fn taken(&self, number: i64) -> Answered<()>;
}

pub trait Vaults {
    fn vault(&self, version: Option<i64>) -> Answered<Option<Vault>>;
    fn open_vault(&self, algorithm: &str, auth: &Value) -> Answered<i64>;
    fn change_vault(&self, version: i64, auth: &Value) -> Answered<()>;
    fn drop_vault(&self, version: i64) -> Answered<()>;
    fn deposit(&self, version: i64, found: &[Deposit]) -> Answered<()>;
    fn deposits(&self, version: i64, place: Place<'_>) -> Answered<Vec<Deposit>>;
    fn withdraw(&self, version: i64, place: Place<'_>) -> Answered<()>;
}

pub trait House: People + Halls + Log + Keeping + Keys + Vaults {}

impl<T: People + Halls + Log + Keeping + Keys + Vaults> House for T {}
