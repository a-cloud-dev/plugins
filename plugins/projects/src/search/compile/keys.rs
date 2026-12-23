use std::collections::BTreeSet;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::super::ast::{Func, Value};
use super::super::values::{people_of, text_of};
use super::leaf::pattern;
use super::scope::{Scope, set_of};
use crate::access;

const LINKED: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT CASE WHEN $1 ? cast(l."from_id" AS text)
    THEN l."to_id" ELSE l."from_id" END), '[]') FROM "issue_link" l
  WHERE $1 ? cast(l."from_id" AS text) OR $1 ? cast(l."to_id" AS text)"#;

const WATCHED: &str = r#"SELECT coalesce(jsonb_agg("issue_id"), '[]')
  FROM "watcher" WHERE "user_id" = $1"#;

const VOTED: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT "issue_id"), '[]')
  FROM "vote" WHERE $1 ? "user_id""#;

const SEEN: &str = r#"SELECT coalesce(jsonb_agg("issue_id"), '[]')
  FROM "issue_view" WHERE "user_id" = $1"#;

const SAID: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT "issue_id"), '[]')
  FROM "comment" WHERE "audience" IS NULL AND "body_text" ILIKE $1"#;

fn linked(scope: &Scope<'_>, key: &str) -> Result<BTreeSet<String>> {
    let from = scope.issues(&[key.to_lowercase()])?;
    set_of(acloud::db::statement(LINKED).bind(Json(json!(from))))
}

pub fn keys(scope: &Scope<'_>, values: &[Value]) -> Result<BTreeSet<String>> {
    let mut plain = Vec::new();
    let mut found = BTreeSet::new();
    for value in values {
        let me = access::person;
        found.extend(match value {
            Value::Func(Func::LinkedIssues, key) => linked(scope, key)?,
            Value::Func(Func::WatchedIssues, _) => {
                set_of(acloud::db::statement(WATCHED).bind(me()))?
            }
            Value::Func(Func::VotedIssues, _) => {
                set_of(acloud::db::statement(VOTED).bind(Json(json!([me()]))))?
            }
            Value::Func(Func::IssueHistory, _) => set_of(acloud::db::statement(SEEN).bind(me()))?,
            other => {
                plain.push(text_of(other)?.to_lowercase());
                BTreeSet::new()
            }
        });
    }
    found.extend(scope.issues(&plain)?);
    Ok(found)
}

pub fn voted(values: &[Value]) -> Result<BTreeSet<String>> {
    let mut people = Vec::new();
    for value in values {
        people.extend(people_of(value)?);
    }
    set_of(acloud::db::statement(VOTED).bind(Json(json!(people))))
}

pub fn said(value: &Value) -> Result<BTreeSet<String>> {
    set_of(acloud::db::statement(SAID).bind(pattern(text_of(value)?)))
}
