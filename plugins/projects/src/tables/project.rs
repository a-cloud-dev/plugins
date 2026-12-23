use acloud::prelude::*;

#[acloud::resource("view", "edit", "administer", "delete", "share")]
#[derive(Table)]
pub struct Project {
    pub id: Id,
    pub key: String,
    pub name: String,
    pub description: String,
    pub lead_id: Option<String>,
    pub color: String,
    pub kind: String,
    pub issue_counter: i64,
    pub created_by: String,
    pub created_at: i64,
    pub archived_at: Option<i64>,
}

#[derive(Table)]
pub struct ProjectStar {
    pub id: Id,
    pub project_id: i64,
    pub user_id: String,
}

#[derive(Table)]
pub struct Sprint {
    pub id: Id,
    pub project_id: i64,
    pub board_id: i64,
    pub name: String,
    pub goal: String,
    pub state: String,
    pub starts_at: Option<i64>,
    pub ends_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub committed_points: Option<f64>,
    pub completed_points: Option<f64>,
    pub capacity: Option<f64>,
    pub created_at: i64,
}

#[derive(Table)]
pub struct Rule {
    pub id: Id,
    pub project_id: i64,
    pub name: String,
    pub event: String,
    pub to_status_id: Option<i64>,
    pub action: String,
    pub argument: String,
    pub created_by: String,
    pub created_at: i64,
}
