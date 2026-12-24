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
pub struct RuleName {
    pub id: i64,
    pub name: String,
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
    pub rules: Vec<RuleName>,
}

const EXTRAS: &str = r#"SELECT jsonb_build_object(
  'components', (SELECT coalesce(jsonb_agg(c."component_id"), '[]'::jsonb) FROM "issue_component" c WHERE c."issue_id" = $1),
  'versions', (SELECT coalesce(jsonb_agg(v."version_id"), '[]'::jsonb) FROM "issue_version" v WHERE v."issue_id" = $1),
  'affected', (SELECT coalesce(jsonb_agg(a."version_id"), '[]'::jsonb) FROM "issue_affected" a WHERE a."issue_id" = $1),
  'values', (SELECT coalesce(jsonb_agg(jsonb_build_array(cast(f."field_id" AS text), f."value")), '[]'::jsonb) FROM "issue_value" f WHERE f."issue_id" = $1),
  'voters', (SELECT coalesce(jsonb_agg(o."user_id"), '[]'::jsonb) FROM "vote" o WHERE o."issue_id" = $1),
  'sprint', (SELECT s."name" FROM "issue" i JOIN "sprint" s ON s."id" = i."sprint_id" WHERE i."id" = $1),
  'rules', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', r."id", 'name', r."name") ORDER BY r."name"), '[]'::jsonb)
    FROM "rule" r JOIN "issue" m ON m."id" = $1 WHERE r."event" = 'manual' AND r."enabled" AND (r."project_id" = m."project_id"
      OR r."id" IN (SELECT q."rule_id" FROM "rule_project" q WHERE q."project_id" = m."project_id"))),
  'goals', (SELECT coalesce(jsonb_agg(jsonb_build_object('id', g."id", 'name', g."name", 'state', g."state") ORDER BY g."name"), '[]'::jsonb)
    FROM "goal_work" w JOIN "goal" g ON g."id" = w."goal_id" WHERE w."issue_id" = $1))"#;

pub fn of(issue: i64) -> Result<Extras> {
    let found: Option<(Json<Extras>,)> = acloud::db::statement(EXTRAS).bind(issue).one()?;
    found
        .map(|(Json(extras),)| extras)
        .ok_or_else(fail::not_found)
}
