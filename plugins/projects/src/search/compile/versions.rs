use std::collections::BTreeSet;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::super::ast::{Func, Value};
use super::super::values::text_of;
use super::scope::{Named, Scope, set_of};

const FOUND: &str = r#"SELECT coalesce(jsonb_agg(v."id"), '[]') FROM (
    SELECT "id", row_number() OVER (PARTITION BY "project_id" ORDER BY "release_date" DESC NULLS LAST, "id" DESC) AS "late",
      row_number() OVER (PARTITION BY "project_id" ORDER BY "release_date" NULLS LAST, "id") AS "early"
    FROM "fix_version"
    WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
      AND "released" = $2 AND ($3 = 'all' OR NOT "archived")) v
  WHERE $3 = 'all' OR ($3 = 'late' AND v."late" = 1) OR ($3 = 'early' AND v."early" = 1)"#;

fn chosen(scope: &Scope<'_>, func: Func, names: &[String]) -> Result<Option<BTreeSet<String>>> {
    let (released, which) = match func {
        Func::ReleasedVersions => (true, "all"),
        Func::UnreleasedVersions => (false, "all"),
        Func::LatestReleased => (true, "late"),
        Func::EarliestUnreleased => (false, "early"),
        _ => return Ok(None),
    };
    let projects = if names.is_empty() {
        scope.projects()
    } else {
        let names: Vec<String> = names.iter().map(|name| name.to_lowercase()).collect();
        let ids = scope.ids(Named::Project, &names)?;
        Json(json!(
            ids.iter()
                .filter_map(|id| id.parse::<i64>().ok())
                .collect::<Vec<_>>()
        ))
    };
    let asked = acloud::db::statement(FOUND).bind(projects).bind(released);
    set_of(asked.bind(which.to_owned())).map(Some)
}

pub fn found(scope: &Scope<'_>, values: &[Value]) -> Result<BTreeSet<String>> {
    let mut names = Vec::new();
    let mut found = BTreeSet::new();
    for value in values {
        if let Value::Func(func, arguments) = value
            && let Some(ids) = chosen(scope, *func, arguments)?
        {
            found.extend(ids);
            continue;
        }
        names.push(text_of(value)?.to_lowercase());
    }
    found.extend(scope.ids(Named::Version, &names)?);
    Ok(found)
}
