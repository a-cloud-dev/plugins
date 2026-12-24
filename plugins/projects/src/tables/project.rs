use acloud::http::Json;
use acloud::prelude::*;

use crate::project::drawing::Drawing;
use crate::project::rights::Rights;
use crate::project::workdays::DaysOff;
use crate::rules::Step;

#[acloud::resource("view", "edit", "administer", "delete", "share")]
#[derive(Table, Clone, acloud::serde::Deserialize)]
#[serde(crate = "acloud::serde")]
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
    pub rights: Option<Json<Rights>>,
    pub follows_id: Option<i64>,
    pub days_off: Option<Json<DaysOff>>,
    pub drawing: Option<Json<Drawing>>,
}

#[derive(Table)]
pub struct ProjectStar {
    pub id: Id,
    pub project_id: i64,
    pub user_id: String,
}

#[derive(Table)]
#[table(unique(project_id, user_id))]
pub struct ProjectPerson {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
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
    pub created_by: String,
    pub created_at: i64,
    pub enabled: bool,
    pub field: Option<String>,
    pub query: String,
    pub steps: Json<Vec<Step>>,
    pub days: Json<Vec<i32>>,
    pub hour: i32,
    pub zone: String,
    pub ran_on: Option<String>,
}

#[derive(Table)]
#[table(unique(rule_id, project_id))]
pub struct RuleProject {
    pub id: Id,
    #[references(Rule, on_delete = cascade)]
    pub rule_id: i64,
    #[index]
    #[references(Project, on_delete = cascade)]
    pub project_id: i64,
}

#[derive(Table)]
#[table(index(project_id, at))]
pub struct RuleLog {
    pub id: Id,
    pub project_id: i64,
    #[references(Rule, on_delete = cascade)]
    pub rule_id: i64,
    #[references(Issue, on_delete = cascade)]
    pub issue_id: Option<i64>,
    pub gone: String,
    pub at: i64,
    pub outcome: String,
    pub detail: String,
}

#[derive(Table, Clone, acloud::serde::Deserialize)]
#[serde(crate = "acloud::serde")]
#[table(unique(project_id, name))]
pub struct SecurityLevel {
    pub id: Id,
    #[references(Project, on_delete = cascade)]
    pub project_id: i64,
    pub name: String,
    pub least: Option<i32>,
    pub people: Json<Vec<String>>,
    pub standard: bool,
}
