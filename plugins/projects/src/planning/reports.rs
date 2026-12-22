use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::sprints::SprintView;
use crate::access::{self, Level};
use crate::dates::{self, DAY};
use crate::tables::{Issue, Sprint};

const MAX_POINTS: i64 = 400;
const BEGUN_SPRINTS: usize = 100;
const VELOCITY_SPRINTS: usize = 8;

#[acloud::data]
pub struct BurndownPoint {
    pub at: i64,
    pub remaining: f64,
    pub ideal: f64,
}

#[acloud::data]
pub struct FlowPoint {
    pub at: i64,
    pub todo: i64,
    pub progress: i64,
    pub done: i64,
}

#[acloud::data]
pub struct VelocityBar {
    pub sprint: String,
    pub committed: f64,
    pub completed: f64,
}

#[acloud::data]
pub struct ThroughputPoint {
    pub at: i64,
    pub created: i64,
    pub resolved: i64,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub sprint: Option<SprintView>,
    pub sprint_done: i64,
    pub sprint_open: i64,
    pub burndown: Vec<BurndownPoint>,
    pub flow: Vec<FlowPoint>,
    pub velocity: Vec<VelocityBar>,
    pub throughput: Vec<ThroughputPoint>,
}

fn sprint_of(project: i64, wanted: Option<i64>) -> Result<Option<Sprint>> {
    if let Some(id) = wanted {
        return Sprint::find(Id::from(id)).map(|s| s.filter(|s| s.project_id == project));
    }
    if let Some(active) = super::board::active_sprint(project)? {
        return Ok(Some(active));
    }
    Sprint::query()
        .filter(Sprint::PROJECT_ID.eq(project))
        .filter(Sprint::STATE.ne("planned".to_owned()))
        .order_by_desc("id")
        .first()
}

pub fn begun(project: i64) -> Result<Vec<SprintView>> {
    access::require(project, Level::Viewer)?;
    let mut found = Sprint::query()
        .filter(Sprint::PROJECT_ID.eq(project))
        .filter(Sprint::STATE.ne("planned".to_owned()))
        .order_by_desc("id")
        .all()?;
    found.truncate(BEGUN_SPRINTS);
    Ok(found.into_iter().map(SprintView::from).collect())
}

fn burndown(sprint: &Sprint, issues: &[Issue]) -> Vec<BurndownPoint> {
    let (Some(start), Some(end)) = (sprint.starts_at, sprint.ends_at) else {
        return Vec::new();
    };
    let scope: f64 = issues.iter().filter_map(|i| i.points).sum();
    let committed = sprint.committed_points.unwrap_or(0.0).max(scope);
    let last = end
        .max(sprint.completed_at.unwrap_or(end))
        .min(dates::now());
    let span = (end - start).max(1) as f64;
    let first_day = start.div_euclid(DAY) * DAY;
    (0..MAX_POINTS)
        .map(|n| first_day + n * DAY)
        .take_while(|day| *day <= last)
        .map(|day| {
            let done: f64 = issues
                .iter()
                .filter(|i| i.resolved_at.is_some_and(|at| at < day + DAY))
                .filter_map(|i| i.points)
                .sum();
            let elapsed = ((day - start).max(0) as f64 / span).min(1.0);
            BurndownPoint {
                at: day,
                remaining: scope - done,
                ideal: committed * (1.0 - elapsed),
            }
        })
        .collect()
}

fn days(count: i64) -> Json<acloud::serde_json::Value> {
    let today = dates::now().div_euclid(DAY) * DAY;
    let days: Vec<i64> = (0..count).rev().map(|n| today - n * DAY).collect();
    Json(json!(days))
}

fn flow(project: i64, count: i64) -> Result<Vec<FlowPoint>> {
    let rows: Vec<(i64, i64, i64, i64)> = acloud::db::statement(
        r#"WITH "day" AS (SELECT cast(jsonb_array_elements_text($1) AS bigint) AS "at"),
           "span" AS (SELECT l."category", l."at" AS "since",
               lead(l."at") OVER (PARTITION BY l."issue_id" ORDER BY l."at", l."id") AS "until"
             FROM "status_log" l JOIN "issue" i ON i."id" = l."issue_id"
             WHERE i."project_id" = $2)
           SELECT d."at",
             count(*) FILTER (WHERE s."category" = 'todo'),
             count(*) FILTER (WHERE s."category" = 'progress'),
             count(*) FILTER (WHERE s."category" = 'done')
           FROM "day" d LEFT JOIN "span" s ON s."since" < d."at" + 86400
             AND (s."until" IS NULL OR s."until" >= d."at" + 86400)
           GROUP BY d."at" ORDER BY d."at""#,
    )
    .bind(days(count))
    .bind(project)
    .rows()?;
    Ok(rows
        .into_iter()
        .map(|(at, todo, progress, done)| FlowPoint {
            at,
            todo,
            progress,
            done,
        })
        .collect())
}

fn throughput(project: i64, count: i64) -> Result<Vec<ThroughputPoint>> {
    let rows: Vec<(i64, i64, i64)> = acloud::db::statement(
        r#"WITH "day" AS (SELECT cast(jsonb_array_elements_text($1) AS bigint) AS "at")
           SELECT d."at",
             (SELECT count(*) FROM "issue" i WHERE i."project_id" = $2
                AND i."created_at" >= d."at" AND i."created_at" < d."at" + 86400),
             (SELECT count(*) FROM "issue" i WHERE i."project_id" = $2
                AND i."resolved_at" >= d."at" AND i."resolved_at" < d."at" + 86400)
           FROM "day" d ORDER BY d."at""#,
    )
    .bind(days(count))
    .bind(project)
    .rows()?;
    Ok(rows
        .into_iter()
        .map(|(at, created, resolved)| ThroughputPoint {
            at,
            created,
            resolved,
        })
        .collect())
}

fn velocity(project: i64) -> Result<Vec<VelocityBar>> {
    let mut closed = Sprint::query()
        .filter(Sprint::PROJECT_ID.eq(project))
        .filter(Sprint::STATE.eq("closed".to_owned()))
        .order_by_desc("id")
        .all()?;
    closed.truncate(VELOCITY_SPRINTS);
    closed.reverse();
    Ok(closed
        .into_iter()
        .map(|s| VelocityBar {
            sprint: s.name,
            committed: s.committed_points.unwrap_or(0.0),
            completed: s.completed_points.unwrap_or(0.0),
        })
        .collect())
}

pub fn report(project: i64, sprint: Option<i64>, count: i64) -> Result<Report> {
    access::require(project, Level::Viewer)?;
    let count = count.clamp(7, 180);
    let sprint = sprint_of(project, sprint)?;
    let issues = match &sprint {
        Some(sprint) => Issue::query()
            .filter(Issue::SPRINT_ID.eq(sprint.id.get()))
            .all()?,
        None => Vec::new(),
    };
    let done = issues.iter().filter(|i| i.resolved_at.is_some()).count();
    Ok(Report {
        sprint_done: done as i64,
        sprint_open: (issues.len() - done) as i64,
        burndown: sprint
            .as_ref()
            .map(|s| burndown(s, &issues))
            .unwrap_or_default(),
        sprint: sprint.map(SprintView::from),
        flow: flow(project, count)?,
        velocity: velocity(project)?,
        throughput: throughput(project, count)?,
    })
}
