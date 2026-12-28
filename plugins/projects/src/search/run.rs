use std::collections::{BTreeSet, HashMap};

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::compile::{self, Clause};
use super::parse;
use crate::access::Visible;
use crate::issue::more;
use crate::issue::rows::{self, IssueRow};
use crate::names::Names;

#[macro_use]
mod conditions;
#[macro_use]
mod matching;
mod quick;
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
           WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))"#,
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

fn matching(clause: &Clause, visible: &Visible) -> Result<BTreeSet<String>> {
    let clause = settled(clause.clone(), visible)?;
    let found: Option<(Json<Vec<i64>>,)> = acloud::db::statement(sql::IDS)
        .bind(visible.sight_of(clause.projects()))
        .bind(Json(clause.parameter()))
        .one()?;
    let ids = found.map(|(Json(ids),)| ids).unwrap_or_default();
    Ok(ids.into_iter().map(|id| id.to_string()).collect())
}

fn count(clause: &Clause, visible: &Visible) -> Result<i64> {
    let total: Option<(i64,)> = acloud::db::statement(sql::COUNT)
        .bind(visible.sight_of(clause.projects()))
        .bind(Json(clause.parameter()))
        .one()?;
    Ok(total.map_or(0, |(n,)| n))
}

fn settled(mut clause: Clause, visible: &Visible) -> Result<Clause> {
    for part in std::mem::take(&mut clause.also) {
        clause.only(matching(&part, visible)?);
    }
    Ok(clause)
}

fn single(mut clauses: Vec<Clause>, visible: &Visible) -> Result<Option<Clause>> {
    let Some(first) = clauses.pop() else {
        return Ok(None);
    };
    if clauses.is_empty() {
        return Ok(Some(settled(first, visible)?).filter(|clause| !clause.impossible));
    }
    let mut ids = matching(&first, visible)?;
    for clause in &clauses {
        ids.extend(matching(clause, visible)?);
    }
    let mut union = Clause::default();
    union.only(ids);
    union.settled = true;
    Ok(Some(union).filter(|clause| !clause.impossible))
}

pub fn every(query: &str, visible: &Visible) -> Result<Vec<i64>> {
    let compiled = compile::compile(&parse::parse(query)?, visible)?;
    let Some(clause) = single(compiled.clauses, visible)? else {
        return Ok(Vec::new());
    };
    let found = matching(&clause, visible)?;
    Ok(found.iter().filter_map(|id| id.parse().ok()).collect())
}

pub fn ids(wanted: &Wanted<'_>, visible: &Visible) -> Result<(Vec<i64>, i64)> {
    let compiled = compile::compile(&parse::parse(wanted.query)?, visible)?;
    let Some(clause) = single(compiled.clauses, visible)? else {
        return Ok((Vec::new(), 0));
    };
    let assignees = if compiled.sorts_by_assignee {
        assignee_order(visible)?
    } else {
        json!({})
    };
    let limit = wanted.limit.clamp(1, MAX_PAGE) as i64;
    let offset = wanted.offset.min(MAX_OFFSET) as i64;
    let found: Vec<(i64, i64)> = acloud::db::statement(sql::PAGE)
        .bind(visible.sight_of(clause.projects()))
        .bind(Json(clause.parameter()))
        .bind(Json(compiled.order))
        .bind(Json(assignees))
        .bind(limit)
        .bind(offset)
        .rows()?;
    let total = match found.first() {
        Some((_, total)) => *total,
        None if offset > 0 => count(&clause, visible)?,
        None => 0,
    };
    Ok((found.into_iter().map(|(id, _)| id).collect(), total))
}

pub const SPREADS: [&str; 3] = ["labels", "component", "fixVersion"];

type Counted = (Vec<(String, i64)>, i64);

pub fn grouped(query: &str, group: &str, visible: &Visible) -> Result<Counted> {
    let compiled = compile::compile(&parse::parse(query)?, visible)?;
    let Some(clause) = single(compiled.clauses, visible)? else {
        return Ok((Vec::new(), 0));
    };
    let spreads = SPREADS.contains(&group);
    let text = if spreads { sql::SPREAD } else { sql::GROUPED };
    let counted: Vec<(String, i64)> = acloud::db::statement(text)
        .bind(visible.sight_of(clause.projects()))
        .bind(Json(clause.parameter()))
        .bind(group.to_owned())
        .rows()?;
    let total = if spreads {
        count(&clause, visible)?
    } else {
        counted.iter().map(|(_, issues)| issues).sum()
    };
    Ok((counted, total))
}

pub fn crossed(
    query: &str,
    (group, across): (&str, &str),
    visible: &Visible,
) -> Result<Vec<(String, String, i64)>> {
    let compiled = compile::compile(&parse::parse(query)?, visible)?;
    let Some(clause) = single(compiled.clauses, visible)? else {
        return Ok(Vec::new());
    };
    acloud::db::statement(sql::CROSSED)
        .bind(visible.sight_of(clause.projects()))
        .bind(Json(clause.parameter()))
        .bind(group.to_owned())
        .bind(across.to_owned())
        .rows()
}

pub type SprintRow = (i64, String, String, Option<i64>, i64, i64, f64, f64);

pub type AheadRow = (i64, String, String, String, Option<String>, i64, i64);

macro_rules! asked {
    ($name:ident, $text:expr, $row:ty) => {
        pub fn $name(query: &str, visible: &Visible) -> Result<Vec<$row>> {
            let compiled = compile::compile(&parse::parse(query)?, visible)?;
            let Some(clause) = single(compiled.clauses, visible)? else {
                return Ok(Vec::new());
            };
            acloud::db::statement($text)
                .bind(visible.sight_of(clause.projects()))
                .bind(Json(clause.parameter()))
                .rows()
        }
    };
    ($name:ident, $text:expr, $row:ty, since $(, $now:ident)?) => {
        pub fn $name(query: &str, since: i64, $($now: i64,)? visible: &Visible) -> Result<Vec<$row>> {
            let compiled = compile::compile(&parse::parse(query)?, visible)?;
            let Some(clause) = single(compiled.clauses, visible)? else {
                return Ok(Vec::new());
            };
            acloud::db::statement($text)
                .bind(visible.sight_of(clause.projects()))
                .bind(Json(clause.parameter()))
                .bind(since)
                $(.bind($now))?
                .rows()
        }
    };
}

asked!(sprinting, sql::SPRINTS, SprintRow);
asked!(ahead, sql::AHEAD, AheadRow);
asked!(latest, sql::LATEST, (i64,));
asked!(flowing, sql::FLOWING, (i64, i64, i64), since);
asked!(ages, sql::AGES, (i64, i64, f64), since, now);
asked!(staying, sql::STAYS, (String, i64, f64), since, now);
asked!(solved, sql::SOLVED, (i64, i64, f64), since);

pub fn search(query: &str, offset: usize, limit: usize) -> Result<IssuePage> {
    let visible = Visible::load()?;
    let wanted = Wanted {
        query,
        offset,
        limit,
    };
    let (ids, total) = ids(&wanted, &visible)?;
    let mut issues = rows::load(&ids)?;
    more::fill(&mut issues)?;
    Ok(IssuePage { issues, total })
}

pub fn visible(ids: &[i64]) -> Result<Vec<IssueRow>> {
    let visible = Visible::load()?;
    let mut issues = rows::load(ids)?;
    issues.retain(|issue| visible.level(issue.project_id).is_some());
    more::fill(&mut issues)?;
    Ok(issues)
}

pub fn among(query: &str, issues: &[IssueRow]) -> Result<Vec<i64>> {
    if issues.is_empty() {
        return Ok(Vec::new());
    }
    let keys: Vec<&str> = issues.iter().map(|row| row.key.as_str()).collect();
    let inside = format!("key IN ({})", keys.join(", "));
    every(
        &super::all_of(&[inside, query.to_owned()]),
        &Visible::load()?,
    )
}

pub fn quick(text: &str, limit: usize) -> Result<Vec<IssueHit>> {
    let text: String = text.trim().chars().take(100).collect();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let visible = Visible::load()?;
    let found: Vec<(Json<IssueHit>,)> = acloud::db::statement(quick::QUICK)
        .bind(visible.sight())
        .bind(text)
        .bind(limit.clamp(1, 50) as i64)
        .rows()?;
    Ok(found.into_iter().map(|(Json(hit),)| hit).collect())
}
