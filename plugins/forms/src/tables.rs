use std::collections::BTreeMap;

use acloud::prelude::*;

use crate::answer::Values;
use crate::paper::{Head, Paper, Retired, Rules};

#[acloud::resource("view", "edit", "share")]
#[derive(Table)]
pub struct Brand {
    pub id: Id,
    #[person(stays)]
    #[index]
    pub owner: String,
    pub name: String,
    pub colour: String,
    pub logo: Option<String>,
    pub picture: Option<String>,
    pub closing: String,
    pub standard: bool,
}

#[acloud::resource("view", "edit", "share")]
#[derive(Table)]
pub struct Form {
    pub id: Id,
    #[person(stays)]
    #[index]
    pub owner: String,
    pub title: String,
    pub head: Json<Head>,
    pub paper: Json<Paper>,
    pub retired: Json<Retired>,
    pub rules: Json<Rules>,
    #[references(Brand, on_delete = restrict)]
    #[index]
    pub brand: Option<Id>,
    pub state: String,
    pub wide: bool,
    pub rev: i64,
    pub news: i64,
    pub reminded_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub edited_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[acloud::resource("view", "share")]
pub struct Results;

#[acloud::resource("fill", "share", to_see = "fill")]
pub struct Sheet;

#[acloud::resource("decide", "share", to_see = "decide")]
pub struct Office;

#[derive(Table)]
pub struct Picture {
    pub id: Id,
    #[references(Form, on_delete = cascade)]
    #[index]
    pub form: Id,
    #[index]
    pub blob: String,
    pub idle_since: Option<Timestamp>,
}

#[derive(Clone, Table)]
pub struct Answer {
    pub id: Id,
    #[references(Form, on_delete = cascade)]
    #[index]
    pub form: Id,
    #[index]
    pub code: String,
    #[person(stays)]
    #[index]
    pub person: Option<String>,
    pub sent_at: Option<Timestamp>,
    pub changed_at: Option<Timestamp>,
    pub given: Json<Values>,
    pub by_hand: Json<BTreeMap<String, u32>>,
    pub state: String,
    pub rev: i64,
    pub shown: bool,
}

#[derive(Table)]
pub struct Crowd {
    pub id: Id,
    #[references(Form, on_delete = cascade)]
    #[index]
    pub form: Id,
    pub people: Json<Vec<String>>,
}

#[derive(Table)]
pub struct AnswerFile {
    pub id: Id,
    #[references(Answer, on_delete = cascade)]
    #[index]
    pub answer: Id,
    pub code: String,
    pub item: String,
    pub name: String,
    pub blob: String,
}

#[derive(Table)]
pub struct Follower {
    pub id: Id,
    #[references(Form, on_delete = cascade)]
    #[index]
    pub form: Id,
    #[person(goes)]
    #[index]
    pub person: String,
    pub tell: String,
    pub told: i64,
    pub folder: Option<String>,
    pub file: Option<String>,
    pub files: bool,
    pub news: i64,
    pub rev: i64,
}

#[derive(Table)]
pub struct Copied {
    pub id: Id,
    #[references(Follower, on_delete = cascade)]
    #[index]
    pub follower: Id,
    #[references(AnswerFile, on_delete = cascade)]
    #[index]
    pub file: Id,
    pub failed: bool,
}

#[derive(Table)]
pub struct Approver {
    pub id: Id,
    #[references(Form, on_delete = cascade)]
    #[index]
    pub form: Id,
    #[person(goes)]
    #[index]
    pub person: String,
}

#[derive(Table)]
pub struct Decider {
    pub id: Id,
    #[references(Answer, on_delete = cascade)]
    #[index]
    pub answer: Id,
    #[person(goes)]
    #[index]
    pub person: String,
    pub agreed: bool,
}

#[derive(Table)]
pub struct Step {
    pub id: Id,
    #[references(Answer, on_delete = cascade)]
    #[index]
    pub answer: Id,
    #[person(stays)]
    #[index]
    pub person: String,
    pub word: String,
    pub words: String,
    pub at: Timestamp,
}
