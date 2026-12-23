use acloud::http::Json;
use acloud::prelude::*;

use crate::planning::plan::Shift;

#[derive(Table)]
pub struct PlanScenario {
    pub id: Id,
    #[index]
    pub owner_id: String,
    pub name: String,
    pub projects: String,
    pub shifts: Json<Vec<Shift>>,
    pub changed_at: i64,
}
