use std::collections::BTreeSet;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::super::QueryError;
use super::super::ast::{Field, Value};
use super::super::values::text_of;
use super::scope::set_of;

const HELD: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT "issue_id"), '[]') FROM "code_item"
  WHERE ($1 = '' OR "kind" = $1) AND ($2 = '[]'::jsonb OR $2 ? "state")"#;

fn words(field: Field) -> (&'static str, &'static [&'static str]) {
    match field {
        Field::Pull => ("pull", &["open", "draft", "merged", "closed"]),
        _ => ("build", &["running", "passed", "failed", "stopped"]),
    }
}

pub fn equal(field: Field, values: &[Value]) -> Result<BTreeSet<String>> {
    let (kind, known) = words(field);
    let mut states = Vec::new();
    for value in values {
        let state = text_of(value)?.to_lowercase();
        if !known.contains(&state.as_str()) {
            let known = known.join(", ");
            return Err(QueryError::new(
                format!("{state} is unknown, use {known}"),
                format!("{state} ist unbekannt, möglich sind {known}"),
                0,
            )
            .into());
        }
        states.push(state);
    }
    held(kind, &states)
}

fn held(kind: &str, states: &[String]) -> Result<BTreeSet<String>> {
    let statement = acloud::db::statement(HELD).bind(kind.to_owned());
    set_of(statement.bind(Json(json!(states))))
}

pub fn filled(field: Field) -> Result<Option<BTreeSet<String>>> {
    Ok(Some(match field {
        Field::Pull | Field::Build => held(words(field).0, &[])?,
        Field::Commit => held("commit", &[])?,
        Field::Branch => held("branch", &[])?,
        _ => return Ok(None),
    }))
}
