use std::collections::BTreeSet;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::super::ast::{Func, Op, Value};
use super::super::values::{instant, people_of, text_of};
use super::leaf::{is_day, pattern, unfit};
use super::scope::{Named, Scope, set_of};
use super::ties;
use crate::access;
use crate::dates::DAY;
use crate::zone;

const WATCHED: &str = r#"SELECT coalesce(jsonb_agg("issue_id"), '[]')
  FROM "watcher" WHERE "user_id" = $1"#;

const VOTED: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT "issue_id"), '[]')
  FROM "vote" WHERE $1 ? "user_id""#;

const SEEN: &str = r#"SELECT coalesce(jsonb_agg("issue_id"), '[]')
  FROM "issue_view" WHERE "user_id" = $1"#;

const SAID: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT "issue_id"), '[]')
  FROM "comment" WHERE "audience" IS NULL AND "body_text" ILIKE $1"#;

const BELOW: &str = r#"WITH RECURSIVE "below" ("id", "depth") AS (
    SELECT i."id", 1 FROM "issue" i WHERE i."parent_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
    UNION SELECT i."id", b."depth" + 1 FROM "issue" i JOIN "below" b ON b."id" = i."parent_id" WHERE b."depth" < 8)
  SELECT coalesce(jsonb_agg(DISTINCT "id"), '[]') FROM "below""#;

const TOUCHED: &str = r#"SELECT coalesce(jsonb_agg(DISTINCT t."id"), '[]') FROM (
    SELECT "issue_id" AS "id", "actor_id" AS "who", "at" FROM "activity"
    UNION ALL SELECT "issue_id", "author_id", "created_at" FROM "comment" WHERE "audience" IS NULL
    UNION ALL SELECT "id", "reporter_id", "created_at" FROM "issue") t
  WHERE $1 ? t."who" AND t."at" BETWEEN $2 AND $3"#;

const BEYOND: &str = r#"SELECT coalesce(jsonb_agg(i."id"), '[]') FROM "issue" i
  WHERE cast(i."project_id" AS text) IN (SELECT jsonb_array_elements_text($1)) AND i."number" BETWEEN $2 AND $3"#;

fn touched(arguments: &[String]) -> Result<BTreeSet<String>> {
    let now = zone::clock();
    let day = |at: usize| arguments.get(at).map(|text| Value::Text(text.clone()));
    let who = people_of(&day(0).unwrap_or(Value::Empty))?;
    let from = day(1).map_or(Ok(0), |value| instant(&value, now))?;
    let until = match day(2) {
        Some(value) if is_day(&value) => instant(&value, now)? + DAY - 1,
        Some(value) => instant(&value, now)?,
        None => now + DAY,
    };
    let asked = acloud::db::statement(TOUCHED).bind(Json(json!(who)));
    set_of(asked.bind(from).bind(until))
}

fn below(scope: &Scope<'_>, arguments: &[String]) -> Result<BTreeSet<String>> {
    let keys: Vec<String> = arguments.iter().map(|key| key.to_lowercase()).collect();
    let from = scope.issues(&keys)?;
    let from: Vec<i64> = from.iter().filter_map(|id| id.parse().ok()).collect();
    set_of(acloud::db::statement(BELOW).bind(Json(json!(from))))
}

pub fn beyond(scope: &Scope<'_>, op: Op, value: &Value) -> Result<BTreeSet<String>> {
    let text = text_of(value)?.to_lowercase();
    let parts = text.rsplit_once('-');
    let (key, at) = parts
        .and_then(|(key, number)| Some((key, number.parse::<i64>().ok()?)))
        .ok_or_else(|| {
            unfit(
                "compare a key with a key like WEB-12",
                "Bitte mit einem Schlüssel wie WEB-12 vergleichen",
            )
        })?;
    let (low, high) = match op {
        Op::Gt => (at + 1, i64::MAX),
        Op::Ge => (at, i64::MAX),
        Op::Lt => (0, at - 1),
        _ => (0, at),
    };
    let project = scope.ids(Named::Project, &[key.to_owned()])?;
    let asked = acloud::db::statement(BEYOND).bind(Json(json!(project)));
    set_of(asked.bind(low).bind(high))
}

pub fn keys(scope: &Scope<'_>, values: &[Value]) -> Result<BTreeSet<String>> {
    let mut plain = Vec::new();
    let mut found = BTreeSet::new();
    for value in values {
        let me = access::person;
        found.extend(match value {
            Value::Func(Func::LinkedIssues, arguments) => ties::linked(scope, arguments)?,
            Value::Func(Func::UpdatedBy, arguments) => touched(arguments)?,
            Value::Func(Func::ChildrenOf, arguments) => below(scope, arguments)?,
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
