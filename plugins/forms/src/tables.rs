use acloud::prelude::*;

use crate::paper::{Head, Paper, Retired, Rules};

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
    pub state: String,
    pub wide: bool,
    pub rev: i64,
    pub created_at: Timestamp,
    pub edited_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

#[acloud::resource("view", "share")]
pub struct Results;

#[acloud::resource("fill", "share", to_see = "fill")]
pub struct Sheet;

#[derive(Table)]
pub struct Picture {
    pub id: Id,
    #[references(Form, on_delete = cascade)]
    #[index]
    pub form: Id,
    #[index]
    pub blob: String,
}
