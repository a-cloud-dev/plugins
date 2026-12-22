use acloud::prelude::*;

#[acloud::resource("view", "edit", "delete", "share")]
#[derive(Table)]
pub struct SavedFilter {
    pub id: Id,
    pub owner_id: String,
    pub name: String,
    pub query: String,
    pub created_at: i64,
}

#[derive(Table)]
pub struct IssueView {
    pub id: Id,
    pub user_id: String,
    pub issue_id: i64,
    pub viewed_at: i64,
}

#[derive(Table)]
pub struct Reminder {
    pub id: Id,
    pub user_id: String,
    pub issue_id: i64,
    pub due_date: String,
}

#[derive(Table)]
pub struct Gadget {
    pub id: Id,
    pub user_id: String,
    pub title: String,
    pub kind: String,
    pub query: String,
    pub group_by: Option<String>,
    pub position: i32,
    pub created_at: i64,
}
