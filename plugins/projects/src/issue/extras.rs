use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::fail;

#[acloud::data]
pub struct GoalName {
    pub id: i64,
    pub name: String,
    pub state: String,
}

#[acloud::data]
pub struct Extras {
    pub components: Vec<i64>,
    pub versions: Vec<i64>,
    pub affected: Vec<i64>,
    pub values: Vec<(String, Value)>,
    pub voters: Vec<String>,
    pub goals: Vec<GoalName>,
    pub sprint: Option<String>,
}

const EXTRAS: &str = r#"SELECT jsonb_build_object(
  'components', (SELECT coalesce(jsonb_agg(c."component_id"), '[]'::jsonb) FROM "issue_component" c WHERE c."issue_id" = $1),
  'versions', (SELECT coalesce(jsonb_agg(v."version_id"), '[]'::jsonb) FROM "issue_version" v WHERE v."issue_id" = $1),
  'affected', (SELECT coalesce(jsonb_agg(a."version_id"), '[]'::jsonb) FROM "issue_affected" a WHERE a."issue_id" = $1),
  'values', (SELECT coalesce(jsonb_agg(jsonb_build_array(cast(f."field_id" AS text), f."value")), '[]'::jsonb) FROM "issue_value" f WHERE f."issue_id" = $1),
  'voters', (SELECT coalesce(jsonb_agg(o."user_id"), '[]'::jsonb) FROM "vote" o WHERE o."issue_id" = $1),
  'sprint', (SELECT s."name" FROM "issue" i JOIN "sprint" s ON s."id" = i."sprint_id" WHERE i."id" = $1),
  'goals', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', g."id", 'name', g."name", 'state', g."state") ORDER BY g."name"), '[]'::jsonb)
    FROM "goal_work" w JOIN "goal" g ON g."id" = w."goal_id" WHERE w."issue_id" = $1))"#;

pub fn of(issue: i64) -> Result<Extras> {
    let found: Option<(Json<Extras>,)> = acloud::db::statement(EXTRAS).bind(issue).one()?;
    found
        .map(|(Json(extras),)| extras)
        .ok_or_else(fail::not_found)
}
