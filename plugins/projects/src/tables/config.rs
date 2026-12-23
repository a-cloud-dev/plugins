use acloud::http::Json;
use acloud::prelude::*;

use crate::project::gate::Gate;

#[derive(Table)]
pub struct IssueType {
    pub id: Id,
    pub project_id: i64,
    pub name: String,
    pub icon: String,
    pub color: String,
    pub level: i32,
    pub position: i32,
    pub layout: Option<Json<crate::project::layout::Layout>>,
    pub origin_id: Option<i64>,
}

#[derive(Table, Clone, acloud::serde::Deserialize)]
#[serde(crate = "acloud::serde")]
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
#[derive(Clone)]
pub struct Approver {
    pub person: String,
    pub state: String,
    pub at: Option<i64>,
}

#[acloud::data]
#[derive(Clone)]
pub struct NamedQuery {
    pub name: String,
    pub query: String,
    #[serde(default)]
    pub signal: Option<String>,
}

#[acloud::data]
#[derive(Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct BoardSettings {
    pub everywhere: bool,
    pub swimlane: String,
    pub card_fields: Vec<String>,
    pub quick_filters: Vec<NamedQuery>,
    pub lanes: Vec<NamedQuery>,
    pub colour_by: String,
    pub colours: Vec<NamedQuery>,
}

impl Default for BoardSettings {
    fn default() -> Self {
        Self {
            everywhere: false,
            swimlane: "none".to_owned(),
            card_fields: ["priority", "points", "due", "parent", "labels", "age"]
                .map(str::to_owned)
                .to_vec(),
            quick_filters: Vec::new(),
            lanes: Vec::new(),
            colour_by: "none".to_owned(),
            colours: Vec::new(),
        }
    }
}

#[derive(Table)]
pub struct BoardColumn {
    pub id: Id,
    pub board_id: i64,
    pub name: String,
    pub position: i32,
    pub wip_limit: Option<i32>,
}

#[derive(Table, Clone)]
pub struct Status {
    pub id: Id,
    pub project_id: i64,
    pub name: String,
    pub category: String,
    pub position: i32,
    pub origin_id: Option<i64>,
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
    #[references(IssueType, on_delete = cascade)]
    pub type_id: Option<i64>,
    pub name: String,
    pub from_status_id: Option<i64>,
    pub to_status_id: i64,
    pub gate: Option<Json<Gate>>,
}

#[derive(Table)]
pub struct Component {
    pub id: Id,
    pub project_id: i64,
    pub name: String,
    pub description: Option<String>,
    pub lead_id: Option<String>,
    pub assigns: Option<bool>,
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
    pub driver_id: Option<String>,
    pub approvers: Option<Json<Vec<Approver>>>,
}

#[derive(Table)]
pub struct CustomField {
    pub id: Id,
    pub project_id: i64,
    pub name: String,
    pub kind: String,
    pub options: Json<Vec<String>>,
    pub origin_id: Option<i64>,
}
