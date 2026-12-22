use acloud::http::Json;
use acloud::prelude::*;

#[derive(Table)]
pub struct IssueType {
    pub id: Id,
    pub project_id: i64,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub level: i32,
    pub position: i32,
}

#[derive(Table)]
pub struct Board {
    pub id: Id,
    pub project_id: Option<i64>,
    pub name: String,
    pub kind: String,
    pub query: String,
    pub settings: Json<BoardSettings>,
    pub position: i32,
}

#[acloud::data]
#[derive(Clone, Default)]
pub struct BoardSettings {}

#[derive(Table)]
pub struct BoardColumn {
    pub id: Id,
    pub board_id: i64,
    pub name: String,
    pub position: i32,
    pub wip_limit: Option<i32>,
}

#[derive(Table)]
pub struct Status {
    pub id: Id,
    pub project_id: i64,
    pub name: String,
    pub category: String,
    pub position: i32,
}

#[derive(Table)]
pub struct ColumnStatus {
    pub id: Id,
    pub column_id: i64,
    pub status_id: i64,
}

#[derive(Table)]
pub struct Transition {
    pub id: Id,
    pub project_id: i64,
    pub name: String,
    pub from_status_id: Option<i64>,
    pub to_status_id: i64,
}

#[derive(Table)]
pub struct Component {
    pub id: Id,
    pub project_id: i64,
    pub name: String,
}

#[derive(Table)]
pub struct FixVersion {
    pub id: Id,
    pub project_id: i64,
    pub name: String,
    pub start_date: Option<String>,
    pub release_date: Option<String>,
    pub description: String,
    pub released: bool,
    pub archived: bool,
}

#[derive(Table)]
pub struct CustomField {
    pub id: Id,
    pub project_id: i64,
    pub name: String,
    pub kind: String,
    pub options: Json<Vec<String>>,
}
