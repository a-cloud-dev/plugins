use std::collections::HashMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::{compile, parse};
use crate::access::Visible;
use crate::issue::rows::{self, IssueRow};
use crate::names::Names;

mod sql;

pub const MAX_PAGE: usize = 200;
const MAX_OFFSET: usize = 100_000;

#[acloud::data]
pub struct IssuePage {
    pub issues: Vec<IssueRow>,
    pub total: i64,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct IssueHit {
    pub id: i64,
    pub key: String,
    pub summary: String,
    pub project_name: String,
    pub resolved: bool,
}

fn assignee_order(visible: &Visible) -> Result<Value> {
    let found: Vec<(Option<String>,)> = acloud::db::statement(
        r#"SELECT DISTINCT "assignee_id" FROM "issue"
           WHERE "project_id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))"#,
    )
    .bind(visible.parameter())
    .rows()?;
    let ids: Vec<String> = found.into_iter().filter_map(|(id,)| id).collect();
    let names = Names::load(ids.clone())?;
    let mut sorted: Vec<(String, String)> = ids
        .into_iter()
        .map(|id| (names.get(&id).unwrap_or_default().to_lowercase(), id))
        .collect();
    sorted.sort();
    let order: HashMap<String, usize> = sorted
        .into_iter()
        .enumerate()
        .map(|(at, (_, id))| (id, at))
        .collect();
    Ok(json!(order))
}

pub struct Wanted<'a> {
    pub query: &'a str,
    pub offset: usize,
    pub limit: usize,
}

pub fn ids(wanted: &Wanted<'_>, visible: &Visible) -> Result<(Vec<i64>, i64)> {
    let compiled = compile::compile(&parse::parse(wanted.query)?)?;
    let assignees = if compiled.sorts_by_assignee {
        assignee_order(visible)?
    } else {
        json!({})
    };
    let total: Option<(i64,)> = acloud::db::statement(sql::COUNT)
        .bind(visible.parameter())
        .bind(Json(compiled.clauses.clone()))
        .one()?;
    let limit = wanted.limit.clamp(1, MAX_PAGE) as i64;
    let offset = wanted.offset.min(MAX_OFFSET) as i64;
    let found: Vec<(i64,)> = acloud::db::statement(sql::PAGE)
        .bind(visible.parameter())
        .bind(Json(compiled.clauses))
        .bind(Json(compiled.order))
        .bind(Json(assignees))
        .bind(limit)
        .bind(offset)
        .rows()?;
    let ids = found.into_iter().map(|(id,)| id).collect();
    Ok((ids, total.map_or(0, |(n,)| n)))
}

pub fn search(query: &str, offset: usize, limit: usize) -> Result<IssuePage> {
    let visible = Visible::load()?;
    let wanted = Wanted {
        query,
        offset,
        limit,
    };
    let (ids, total) = ids(&wanted, &visible)?;
    Ok(IssuePage {
        issues: rows::load(&ids)?,
        total,
    })
}

pub fn quick(text: &str, limit: usize) -> Result<Vec<IssueHit>> {
    let text: String = text.trim().chars().take(100).collect();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let visible = Visible::load()?;
    let found: Vec<(Json<IssueHit>,)> = acloud::db::statement(sql::QUICK)
        .bind(visible.parameter())
        .bind(text)
        .bind(limit.clamp(1, 50) as i64)
        .rows()?;
    Ok(found.into_iter().map(|(Json(hit),)| hit).collect())
}
