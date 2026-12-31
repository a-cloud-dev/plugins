use acloud::http::Json;
use acloud::prelude::*;

#[acloud::resource("view", "edit", "delete", "share")]
#[derive(Table)]
pub struct SavedFilter {
    pub id: Id,
    #[person(stays)]
    pub owner_id: String,
    pub name: String,
    pub query: String,
    pub created_at: i64,
}

#[derive(Table)]
#[table(unique(filter_id, user_id))]
pub struct FilterSubscription {
    pub id: Id,
    #[references(SavedFilter, on_delete = cascade)]
    pub filter_id: i64,
    #[index]
    #[person(goes)]
    pub user_id: String,
    pub days: Json<Vec<i32>>,
    pub known: Json<Vec<i64>>,
    pub sent_on: Option<String>,
}

#[derive(Table)]
pub struct IssueView {
    pub id: Id,
    #[person(goes)]
    pub user_id: String,
    pub issue_id: i64,
    pub viewed_at: i64,
}

#[derive(Table)]
pub struct Reminder {
    pub id: Id,
    #[person(goes)]
    pub user_id: String,
    pub issue_id: i64,
    pub due_date: String,
}

#[acloud::resource("view", "edit", "delete", "share")]
#[derive(Table)]
pub struct Dashboard {
    pub id: Id,
    #[index]
    #[person(stays)]
    pub owner_id: String,
    pub name: String,
    pub created_at: i64,
}

#[derive(Table)]
pub struct Gadget {
    pub id: Id,
    #[index]
    #[references(Dashboard, on_delete = cascade)]
    pub dashboard_id: Option<i64>,
    #[person(goes)]
    pub user_id: String,
    pub title: String,
    pub kind: String,
    pub query: String,
    pub group_by: Option<String>,
    pub across: Option<String>,
    pub position: i32,
    pub created_at: i64,
}

#[derive(Table)]
pub struct Quiet {
    pub id: Id,
    #[index]
    #[person(goes)]
    pub user_id: String,
    pub kind: Option<String>,
    #[references(Project, on_delete = cascade)]
    pub project_id: Option<i64>,
}

#[derive(Table)]
pub struct WithoutKeys {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub user_id: String,
}

#[derive(Table)]
pub struct KnownName {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub user_id: String,
    pub name: String,
}
