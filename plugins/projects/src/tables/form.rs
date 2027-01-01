use acloud::http::Json;
use acloud::prelude::*;

use crate::forms::Question;

#[derive(Table)]
pub struct Form {
    pub id: Id,
    #[index]
    #[references(Project, on_delete = cascade)]
    pub project_id: i64,
    pub name: String,
    pub intro: String,
    pub type_id: i64,
    pub questions: Json<Vec<Question>>,
    pub label: Option<String>,
    pub everyone: bool,
    pub open: bool,
}

#[derive(Table)]
#[table(index(form_id, user_id))]
pub struct FormEntry {
    pub id: Id,
    #[references(Form, on_delete = cascade)]
    pub form_id: i64,
    #[unique]
    #[references(Issue, on_delete = cascade)]
    pub issue_id: i64,
    #[person(goes)]
    pub user_id: String,
    pub summary: String,
    pub at: i64,
}
