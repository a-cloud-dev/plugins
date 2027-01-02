use acloud::prelude::*;

use crate::export::Piece;
use crate::facts::Facts;
use crate::history::Step;
use crate::inbox::Before;
use crate::own::Choice;
use crate::shelf::{Wanted, Was};

#[derive(Table)]
#[table(unique(person, folder))]
pub struct Source {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub folder: String,
    pub name: String,
    pub run: i64,
    pub is_open: bool,
    #[index]
    pub due: Timestamp,
    pub walked: Option<Timestamp>,
    pub since: Option<Timestamp>,
    pub is_out: bool,
}

#[derive(Table)]
#[table(unique(person, folder), index(source, listed))]
pub struct Place {
    pub id: Id,
    #[references(Source, on_delete = cascade)]
    pub source: Id,
    #[person(goes)]
    pub person: String,
    #[index]
    pub folder: String,
    pub parent: Option<String>,
    pub name: String,
    pub run: i64,
    pub listed: i64,
    pub after: Option<String>,
    pub mixed: bool,
    pub checked: Timestamp,
    pub others: i64,
    pub asked: Option<Timestamp>,
}

#[derive(Table)]
pub struct Past {
    pub id: Id,
    #[person(goes)]
    #[unique]
    pub person: String,
    pub made: Timestamp,
    pub held: Json<Vec<Was>>,
}

#[derive(Table)]
#[table(index(state, turn, id))]
pub struct Paper {
    pub id: Id,
    #[unique]
    pub file: String,
    pub version: String,
    pub name: String,
    pub folded: String,
    pub size: i64,
    pub changed: Timestamp,
    pub state: String,
    pub reason: Option<String>,
    pub turn: i64,
    pub due: Timestamp,
    pub tries: i64,
    pub pages: i64,
    #[index]
    pub print: Option<String>,
    pub picture: Option<String>,
    pub day: Option<String>,
    pub facts: Option<Json<Facts>>,
    pub traits: Option<Json<Vec<u32>>>,
    #[index]
    pub told: i64,
    pub wordless: bool,
    pub languages: Option<String>,
}

#[derive(Table)]
#[table(unique(paper, number))]
pub struct Sheet {
    pub id: Id,
    #[references(Paper, on_delete = cascade)]
    pub paper: Id,
    pub number: i64,
    pub state: String,
    pub text: String,
    pub folded: String,
    pub sure: Option<Json<Vec<(u32, u8)>>>,
    pub codes: Option<String>,
}

#[derive(Table)]
#[table(unique(person, paper), unique(person, archived), index(person, place))]
pub struct Document {
    pub id: Id,
    #[index]
    pub mark: Option<i64>,
    #[person(goes)]
    pub person: String,
    #[index]
    #[references(Paper, on_delete = cascade)]
    pub paper: Id,
    pub place: i64,
    pub run: i64,
    pub added: Timestamp,
    pub lost: Option<Timestamp>,
    pub date: Option<String>,
    pub sender: Option<i64>,
    pub kind: Option<i64>,
    pub amount: Option<i64>,
    pub currency: Option<String>,
    pub number: Option<String>,
    pub settled: String,
    pub guessed_sender: Option<i64>,
    pub guessed_kind: Option<i64>,
    pub guessed_tags: Option<Json<Vec<i64>>>,
    pub ruled: Option<Json<Vec<i64>>>,
    pub passed: Option<Timestamp>,
    pub changed: Option<Timestamp>,
    #[index]
    pub taught: Option<Timestamp>,
    #[index]
    pub is_stale: bool,
    pub aside: bool,
    pub before: Option<Json<Before>>,
    pub archived: Option<i64>,
    pub is_numbered: bool,
    pub away: Option<Timestamp>,
}

#[derive(Table)]
pub struct Note {
    pub id: Id,
    #[index]
    #[references(Document, on_delete = cascade)]
    pub document: Id,
    pub made: Timestamp,
    pub text: String,
    pub folded: String,
    #[index]
    pub past: Option<i64>,
}

#[derive(Table)]
pub struct Story {
    pub id: Id,
    #[index]
    #[references(Document, on_delete = cascade)]
    pub document: Id,
    pub made: Timestamp,
    pub by: String,
    pub steps: Json<Vec<Step>>,
}

#[derive(Table)]
pub struct Deadline {
    pub id: Id,
    #[unique]
    #[references(Document, on_delete = cascade)]
    pub document: Id,
    pub day: String,
    pub ahead: Option<i64>,
    pub zone: String,
    pub is_done: bool,
    #[index]
    pub at: Option<Timestamp>,
}

#[derive(Table)]
pub struct Bundle {
    pub id: Id,
    #[index]
    #[person(goes)]
    pub person: String,
    pub blob: String,
    pub pieces: Json<Vec<Piece>>,
    pub made: Timestamp,
}

#[derive(Table)]
pub struct Desk {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
    pub folder: String,
    pub name: String,
    pub tags: bool,
}

#[derive(Table)]
pub struct Filing {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
    pub folder: String,
    pub name: String,
    pub pattern: String,
    pub language: String,
}

#[derive(Table)]
pub struct Archive {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
    pub prefix: String,
    pub last: i64,
    pub printed: i64,
    pub is_on: bool,
}

#[derive(Table)]
pub struct Rule {
    pub id: Id,
    #[index]
    #[person(goes)]
    pub person: String,
    pub sender: Option<i64>,
    pub words: String,
    pub kind: Option<i64>,
    pub tag: Option<i64>,
    pub moment: String,
    pub base: String,
    pub days: i64,
    pub is_kind: Option<i64>,
    pub has_tag: Option<i64>,
    pub place: Option<i64>,
    pub names: Option<i64>,
    pub takes: Option<i64>,
    pub tells_me: bool,
    pub note: String,
    pub maker: String,
    pub made: Timestamp,
    pub zone: String,
    pub looked: Option<String>,
    pub if_field: Option<i64>,
    pub if_holds: Option<String>,
    pub if_least: Option<String>,
    pub if_most: Option<String>,
    pub own: Option<i64>,
    pub own_text: Option<String>,
    pub day_field: Option<i64>,
}

#[derive(Table)]
#[table(unique(rule, person))]
pub struct Listener {
    pub id: Id,
    #[references(Rule, on_delete = cascade)]
    pub rule: Id,
    #[index]
    #[person(goes)]
    pub person: String,
}

#[derive(Table)]
#[table(unique(document, rule))]
pub struct Followed {
    pub id: Id,
    #[references(Document, on_delete = cascade)]
    pub document: Id,
    #[index]
    #[references(Rule, on_delete = cascade)]
    pub rule: Id,
    pub at: Timestamp,
    pub is_open: bool,
}

#[derive(Table)]
#[table(unique(rule, document))]
pub struct Telling {
    pub id: Id,
    #[references(Rule, on_delete = cascade)]
    pub rule: Id,
    #[index]
    #[references(Document, on_delete = cascade)]
    pub document: Id,
    pub made: Timestamp,
}

#[derive(Table)]
#[table(unique(person, sort, folded))]
pub struct Label {
    pub id: Id,
    #[index]
    pub mark: Option<i64>,
    #[person(goes)]
    pub person: String,
    pub sort: String,
    pub name: String,
    pub folded: String,
    pub code: Option<String>,
    #[index]
    pub parent: Option<i64>,
    pub colour: Option<String>,
    pub is_inbox: bool,
}

#[derive(Table)]
#[table(unique(person, folded))]
pub struct Slot {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub name: String,
    pub folded: String,
    pub sort: String,
    pub choices: Json<Vec<Choice>>,
    pub is_column: bool,
}

#[derive(Table)]
#[table(unique(document, field), index(field, amount))]
pub struct Value {
    pub id: Id,
    #[references(Document, on_delete = cascade)]
    pub document: Id,
    #[references(Slot, on_delete = cascade)]
    pub field: Id,
    pub text: String,
    pub folded: String,
    pub amount: Option<i64>,
}

#[derive(Table)]
#[table(unique(field, document, other))]
pub struct Link {
    pub id: Id,
    #[references(Slot, on_delete = cascade)]
    pub field: Id,
    #[index]
    #[references(Document, on_delete = cascade)]
    pub document: Id,
    #[index]
    #[references(Document, on_delete = cascade)]
    pub other: Id,
}

#[derive(Table)]
#[table(unique(document, label))]
pub struct Tagged {
    pub id: Id,
    #[references(Document, on_delete = cascade)]
    pub document: Id,
    #[index]
    #[references(Label, on_delete = cascade)]
    pub label: Id,
}

#[derive(Table)]
#[table(unique(person, name))]
pub struct View {
    pub id: Id,
    #[index]
    pub mark: Option<i64>,
    #[person(goes)]
    pub person: String,
    pub name: String,
    pub wanted: Json<Wanted>,
}

#[derive(Table)]
pub struct Marks {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
    pub last: i64,
}
