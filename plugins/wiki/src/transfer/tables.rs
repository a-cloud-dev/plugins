use acloud::prelude::*;
use acloud::serde_json::Value;

use super::{Problem, Work};

#[derive(Clone, Table)]
#[table(index(space, person))]
pub struct Transfer {
    pub id: Id,
    #[references(Space, on_delete = cascade)]
    pub space: Id,
    #[person(goes)]
    pub person: String,
    pub name: String,
    pub language: String,
    pub kind: String,
    pub form: String,
    pub title: String,
    pub state: String,
    pub total: i32,
    pub done: i32,
    pub tries: i32,
    pub work: Json<Work>,
    pub problems: Json<Vec<Problem>>,
    pub created_at: Timestamp,
}

#[derive(Table)]
#[table(
    unique(transfer, place),
    index(transfer, title),
    index(transfer, is_done, position)
)]
pub struct TransferItem {
    pub id: Id,
    #[references(Transfer, on_delete = cascade)]
    pub transfer: Id,
    pub place: String,
    pub parent: Option<String>,
    pub position: i32,
    pub title: String,
    pub emoji: String,
    pub source: String,
    pub more: Json<Value>,
    #[references(WikiPage, on_delete = cascade)]
    #[index]
    pub page: Option<Id>,
    pub is_done: bool,
}
