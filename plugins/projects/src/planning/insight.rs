use std::collections::{BTreeMap, HashMap};

use acloud::prelude::*;

use crate::access::{self, Level};
use crate::issue::rows::{self, IssueRow};
use crate::names::Names;
use crate::project::workdays::DaysOff;
use crate::tables::{Issue, Sprint};

const MOST_CLOSED: usize = 2_000;
const CLOSED_SHOWN: usize = 366;

#[acloud::data]
pub struct Outcome {
    pub done: Vec<IssueRow>,
    pub open: Vec<IssueRow>,
    pub removed: Vec<IssueRow>,
    pub added: Vec<i64>,
}

#[acloud::data]
#[derive(Clone)]
pub struct Closed {
    pub id: i64,
    pub key: String,
    pub summary: String,
    pub at: i64,
    pub cycle: i64,
    pub lead: i64,
}

#[acloud::data]
#[derive(Default)]
pub struct Cycle {
    pub count: i64,
    pub average: i64,
    pub median: i64,
    pub most: i64,
    pub issues: Vec<Closed>,
}

#[acloud::data]
pub struct Stay {
    pub status: String,
    pub category: String,
    pub issues: i64,
    pub average: i64,
}

#[acloud::data]
pub struct Load {
    pub name: String,
    pub issues: i64,
    pub points: f64,
    pub minutes: i64,
}

#[acloud::data]
pub struct Tracked {
    pub id: i64,
    pub key: String,
    pub summary: String,
    pub estimate: Option<i64>,
    pub spent: i64,
    pub remaining: Option<i64>,
}

const CHANGES: &str = concat!(
    r#"SELECT a."issue_id", a."at", coalesce(a."old_value" = $3, false), coalesce(a."new_value" = $3, false)
   FROM "issue" i JOIN "activity" a ON a."issue_id" = i."id"
   WHERE i."project_id" = $1 AND a."field" = 'sprint' AND a."at" > $2
     AND (a."old_value" = $3 OR a."new_value" = $3)"#,
    seen!("i", "$4"),
    r#" ORDER BY a."id""#
);

struct Change {
    issue: i64,
    at: i64,
    left: bool,
    joined: bool,
}

fn sprint_changes(sprint: &Sprint) -> Result<Vec<Change>> {
    let found: Vec<(i64, i64, bool, bool)> = acloud::db::statement(CHANGES)
        .bind(sprint.project_id)
        .bind(sprint.starts_at.unwrap_or(i64::MAX))
        .bind(sprint.name.clone())
        .bind(access::sight()?)
        .rows()?;
    Ok(found
        .into_iter()
        .map(|(issue, at, left, joined)| Change {
            issue,
            at,
            left,
            joined,
        })
        .collect())
}

pub fn joined(sprint: &Sprint) -> Result<HashMap<i64, i64>> {
    Ok(sprint_changes(sprint)?
        .into_iter()
        .filter(|change| change.joined)
        .map(|change| (change.issue, change.at))
        .collect())
}

fn gone(changes: &[Change], held: &[Issue]) -> BTreeMap<i64, i64> {
    changes
        .iter()
        .filter(|change| change.left)
        .filter(|change| held.iter().all(|issue| issue.id.get() != change.issue))
        .map(|change| (change.issue, change.at))
        .collect()
}

pub fn carried(sprint: &Sprint, held: &[Issue]) -> Result<i64> {
    let Some(ends) = sprint.completed_at else {
        return Ok(0);
    };
    let gone = gone(&sprint_changes(sprint)?, held);
    Ok(gone.values().filter(|at| **at >= ends).count() as i64)
}

pub fn outcome(sprint: &Sprint, held: &[Issue]) -> Result<Outcome> {
    let changes = sprint_changes(sprint)?;
    let ends = sprint.completed_at.unwrap_or(i64::MAX);
    let gone = gone(&changes, held);
    let left = |after: bool| -> Vec<i64> {
        let fitting = gone.iter().filter(|(_, at)| (**at >= ends) == after);
        fitting.map(|(id, _)| *id).collect()
    };
    let ids = |resolved: bool| {
        held.iter()
            .filter(move |i| i.resolved_at.is_some() == resolved)
    };
    let mut open: Vec<i64> = ids(false).map(|issue| issue.id.get()).collect();
    open.extend(left(true));
    let done: Vec<i64> = ids(true).map(|issue| issue.id.get()).collect();
    Ok(Outcome {
        done: rows::load(&done)?,
        open: rows::load(&open)?,
        removed: rows::load(&left(false))?,
        added: changes
            .iter()
            .filter(|change| change.joined && change.at < ends)
            .map(|change| change.issue)
            .collect(),
    })
}

const CLOSED: &str = concat!(
    r#"SELECT i."id", concat(p."key", '-', i."number"), i."summary", i."resolved_at",
    (SELECT min(l."at") FROM "status_log" l WHERE l."issue_id" = i."id" AND l."category" = 'progress'),
    i."created_at" FROM "issue" i JOIN "project" p ON p."id" = i."project_id"
  WHERE i."project_id" = $1 AND i."resolved_at" >= $2"#,
    seen!("i", "$4"),
    r#"
  ORDER BY i."resolved_at" DESC, i."id" DESC LIMIT $3"#
);

type ClosedRow = (i64, String, String, i64, Option<i64>, i64);

pub fn cycle(project: i64, since: i64) -> Result<Cycle> {
    let (held, _) = access::project(project, Level::Viewer)?;
    let off = DaysOff::of(&held);
    let found: Vec<ClosedRow> = acloud::db::statement(CLOSED)
        .bind(project)
        .bind(since)
        .bind(MOST_CLOSED as i64)
        .bind(access::sight()?)
        .rows()?;
    let mut issues: Vec<Closed> = found
        .into_iter()
        .filter_map(|(id, key, summary, at, started, created)| {
            Some(Closed {
                id,
                key,
                summary,
                at,
                cycle: off.worked_seconds(started?, at),
                lead: off.worked_seconds(created, at),
            })
        })
        .collect();
    let mut times: Vec<i64> = issues.iter().map(|issue| issue.cycle).collect();
    times.sort_unstable();
    let count = times.len();
    let part = |percent: usize| times.get(count * percent / 100).copied().unwrap_or(0);
    let (median, most) = (part(50), part(85));
    issues.truncate(CLOSED_SHOWN);
    Ok(Cycle {
        count: count as i64,
        average: times.iter().sum::<i64>() / count.max(1) as i64,
        median,
        most,
        issues,
    })
}

const STAYS: &str = concat!(
    r#"SELECT s."name", s."category", count(DISTINCT h."issue_id"),
    cast(sum(coalesce(h."until", $3) - h."since") / count(DISTINCT h."issue_id") AS bigint)
  FROM (SELECT l."issue_id", l."status_id", l."at" AS "since",
      lead(l."at") OVER (PARTITION BY l."issue_id" ORDER BY l."at", l."id") AS "until"
    FROM "status_log" l JOIN "issue" i ON i."id" = l."issue_id" WHERE i."project_id" = $1"#,
    seen!("i", "$4"),
    r#") h
  JOIN "status" s ON s."id" = h."status_id"
  WHERE s."category" <> 'done' AND (h."until" IS NULL OR h."until" >= $2)
  GROUP BY s."id", s."name", s."category", s."position" ORDER BY s."position""#
);

pub fn stays(project: i64, since: i64, now: i64) -> Result<Vec<Stay>> {
    let found: Vec<(String, String, i64, i64)> = acloud::db::statement(STAYS)
        .bind(project)
        .bind(since)
        .bind(now)
        .bind(access::sight()?)
        .rows()?;
    Ok(found
        .into_iter()
        .map(|(status, category, issues, average)| Stay {
            status,
            category,
            issues,
            average,
        })
        .collect())
}

const LOADS: &str = concat!(
    r#"SELECT coalesce("assignee_id", ''), count(*), coalesce(sum("points"), 0),
    cast(coalesce(sum("remaining_estimate"), 0) AS bigint)
  FROM "issue" i WHERE "project_id" = $1 AND "resolved_at" IS NULL AND "archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#"
  GROUP BY 1 ORDER BY 2 DESC, 1 LIMIT 100"#
);

pub fn loads(project: i64) -> Result<Vec<Load>> {
    let found: Vec<(String, i64, f64, i64)> = acloud::db::statement(LOADS)
        .bind(project)
        .bind(access::sight()?)
        .rows()?;
    let names = Names::load(found.iter().map(|(id, ..)| id.clone()))?;
    Ok(found
        .into_iter()
        .map(|(id, issues, points, minutes)| Load {
            name: names.get(&id).unwrap_or_default(),
            issues,
            points,
            minutes,
        })
        .collect())
}

const TRACKED: &str = concat!(
    r#"SELECT i."id", concat(p."key", '-', i."number"), i."summary",
    cast(i."original_estimate" AS bigint), cast(coalesce(w."spent", 0) AS bigint),
    cast(i."remaining_estimate" AS bigint)
  FROM "issue" i JOIN "project" p ON p."id" = i."project_id"
  LEFT JOIN (SELECT "issue_id", sum("minutes") AS "spent" FROM "worklog" GROUP BY "issue_id") w
    ON w."issue_id" = i."id"
  WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#" AND (w."spent" IS NOT NULL OR i."original_estimate" IS NOT NULL)
  ORDER BY 5 DESC, i."id" DESC LIMIT 200"#
);

type TrackedRow = (i64, String, String, Option<i64>, i64, Option<i64>);

pub fn tracked(project: i64) -> Result<Vec<Tracked>> {
    let found: Vec<TrackedRow> = acloud::db::statement(TRACKED)
        .bind(project)
        .bind(access::sight()?)
        .rows()?;
    Ok(found
        .into_iter()
        .map(|(id, key, summary, estimate, spent, remaining)| Tracked {
            id,
            key,
            summary,
            estimate,
            spent,
            remaining,
        })
        .collect())
}
