use acloud::http::Json;
use acloud::prelude::*;

use crate::planning::plan::Shift;

#[acloud::resource("view", "edit", "delete", "share")]
#[derive(Table)]
pub struct SavedPlan {
    pub id: Id,
    #[index]
    #[person(stays)]
    pub owner_id: String,
    pub name: String,
    pub projects: Json<Vec<i64>>,
    pub created_at: i64,
}

#[derive(Table)]
pub struct PlanScenario {
    pub id: Id,
    #[index]
    #[references(SavedPlan, on_delete = cascade)]
    pub plan_id: Option<i64>,
    #[index]
    #[person(goes)]
    pub owner_id: String,
    pub name: String,
    pub projects: String,
    pub shifts: Json<Vec<Shift>>,
    pub changed_at: i64,
}
