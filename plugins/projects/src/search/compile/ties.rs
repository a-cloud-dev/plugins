use std::collections::BTreeSet;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::super::QueryError;
use super::super::ast::Value;
use super::super::values::text_of;
use super::scope::{Scope, set_of};

const ENDS: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT CASE WHEN $3 THEN x."other" ELSE x."id" END), '[]') FROM (
    SELECT "from_id" AS "id", "to_id" AS "other", concat("kind", ' out') AS "way" FROM "issue_link"
    UNION ALL SELECT "to_id", "from_id", concat("kind", ' in') FROM "issue_link") x
  WHERE ($1 = '[]'::jsonb OR $1 ? x."way") AND (NOT $3 OR $2 ? cast(x."id" AS text))"#;

fn ways(text: &str) -> Result<&'static [&'static str]> {
    Ok(match text.to_lowercase().as_str() {
        "blocks" => &["blocks out"],
        "is blocked by" => &["blocks in"],
        "blocker" => &["blocks out", "blocks in"],
        "duplicates" => &["duplicates out"],
        "is duplicated by" => &["duplicates in"],
        "duplicate" => &["duplicates out", "duplicates in"],
        "clones" => &["clones out"],
        "is cloned by" => &["clones in"],
        "cloners" => &["clones out", "clones in"],
        "relates" | "relates to" => &["relates out", "relates in"],
        _ => {
            return Err(QueryError::new(
                format!("unknown link {text}, use blocks, is blocked by, relates to, duplicates or clones"),
                format!("Unbekannte Verknüpfung {text}, möglich sind blocks, is blocked by, relates to, duplicates und clones"),
                0,
            )
            .into());
        }
    })
}

fn asked(ways: &[&str], from: &BTreeSet<String>, others: bool) -> Result<BTreeSet<String>> {
    set_of(
        acloud::db::statement(ENDS)
            .bind(Json(json!(ways)))
            .bind(Json(json!(from)))
            .bind(others),
    )
}

pub fn tied(values: &[Value]) -> Result<BTreeSet<String>> {
    let mut wanted = Vec::new();
    for value in values {
        wanted.extend(ways(text_of(value)?)?);
    }
    asked(&wanted, &BTreeSet::new(), false)
}

pub fn any() -> Result<BTreeSet<String>> {
    asked(&[], &BTreeSet::new(), false)
}

pub fn linked(scope: &Scope<'_>, arguments: &[String]) -> Result<BTreeSet<String>> {
    let Some((key, kinds)) = arguments.split_first() else {
        return Ok(BTreeSet::new());
    };
    let mut wanted = Vec::new();
    for kind in kinds {
        wanted.extend(ways(kind)?);
    }
    asked(&wanted, &scope.issues(&[key.to_lowercase()])?, true)
}
