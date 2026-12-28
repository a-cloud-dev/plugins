use std::collections::HashMap;

use acloud::prelude::*;

use super::gathered::{self, Gathered};
use super::insight::{self, Cycle, Load, Outcome, Stay, Tracked};
use super::sprints::SprintView;
use crate::access::{self, Level};
use crate::dates::{self, DAY};
use crate::project::workdays::DaysOff;
use crate::secrecy;
use crate::tables::{Issue, Sprint};
use crate::zone;

const MAX_POINTS: i64 = 366;
const BEGUN_SPRINTS: usize = 100;
const VELOCITY_SPRINTS: usize = 8;

#[acloud::data]
pub struct BurndownPoint {
    pub at: i64,
    pub remaining: Option<f64>,
    pub ideal: f64,
    pub scope: Option<f64>,
    pub done: Option<f64>,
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
    pub id: i64,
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
#[derive(Default)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub sprint: Option<SprintView>,
    pub sprint_done: i64,
    pub sprint_open: i64,
    pub burndown: Vec<BurndownPoint>,
    pub flow: Vec<FlowPoint>,
    pub velocity: Vec<VelocityBar>,
    pub throughput: Vec<ThroughputPoint>,
    pub outcome: Option<Outcome>,
    pub cycle: Option<Cycle>,
    pub stays: Vec<Stay>,
    pub loads: Vec<Load>,
    pub tracked: Vec<Tracked>,
    pub gathered: Option<Gathered>,
}

#[derive(Default)]
pub struct ReportAsked {
    pub kind: String,
    pub sprint: Option<i64>,
    pub days: i64,
}

fn sprint_of(project: i64, wanted: Option<i64>) -> Result<Option<Sprint>> {
    if let Some(id) = wanted {
        return Sprint::find(Id::from(id)).map(|s| s.filter(|s| s.project_id == project));
    }
    if let Some(active) = super::board::active_sprints(project)?.into_iter().next() {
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

fn burndown(sprint: &Sprint, issues: &[Issue]) -> Result<Vec<BurndownPoint>> {
    let (Some(start), Some(end)) = (sprint.starts_at, sprint.ends_at) else {
        return Ok(Vec::new());
    };
    let joined = insight::joined(sprint)?;
    let scope: f64 = issues.iter().filter_map(|i| i.points).sum();
    let committed = sprint.committed_points.unwrap_or(0.0).max(scope);
    let clock = zone::here();
    let closed = sprint.completed_at.map(|at| at + clock.offset);
    let known = closed.unwrap_or(i64::MAX).min(clock.local());
    let last = end.max(closed.unwrap_or(end));
    let first_day = start.div_euclid(DAY) * DAY;
    let (project, _) = access::project(sprint.project_id, Level::Viewer)?;
    let off = DaysOff::of(&project);
    let span = off.worked(first_day, end).max(1) as f64;
    Ok((0..MAX_POINTS)
        .map(|n| first_day + n * DAY)
        .take_while(|day| *day <= last)
        .map(|day| {
            let midnight = day + DAY - clock.offset;
            let done: f64 = issues
                .iter()
                .filter(|i| i.resolved_at.is_some_and(|at| at < midnight))
                .filter_map(|i| i.points)
                .sum();
            let joined: f64 = issues
                .iter()
                .filter(|i| joined.get(&i.id.get()).is_none_or(|at| *at < midnight))
                .filter_map(|i| i.points)
                .sum();
            let elapsed = (off.worked(first_day, day) as f64 / span).min(1.0);
            let told = |value: f64| (day <= known).then_some(value);
            BurndownPoint {
                at: day,
                remaining: told(joined - done),
                ideal: committed * (1.0 - elapsed),
                scope: told(joined),
                done: told(done),
            }
        })
        .collect())
}

pub fn burning(sprint: i64) -> Result<Vec<BurndownPoint>> {
    let Some(sprint) = Sprint::find(Id::from(sprint))? else {
        return Ok(Vec::new());
    };
    access::require(sprint.project_id, Level::Viewer)?;
    burndown(&sprint, &held(&sprint)?)
}

fn held(sprint: &Sprint) -> Result<Vec<Issue>> {
    secrecy::visible(
        Issue::query()
            .filter(Issue::SPRINT_ID.eq(sprint.id.get()))
            .all()?,
    )
}

fn first_day(count: i64) -> i64 {
    zone::here().day() - count + 1
}

const FLOW: &str = concat!(
    r#"WITH "span" AS (SELECT l."category", (l."at" + $4) / 86400 AS "since",
       (lead(l."at") OVER (PARTITION BY l."issue_id" ORDER BY l."at", l."id") + $4) / 86400 AS "until"
     FROM "status_log" l JOIN "issue" i ON i."id" = l."issue_id" WHERE i."project_id" = $1"#,
    seen!("i", "$3"),
    r#"),
   "change" AS (SELECT "category", greatest("since", $2) AS "day", 1 AS "by" FROM "span"
     UNION ALL SELECT "category", greatest("until", $2), -1 FROM "span" WHERE "until" IS NOT NULL)
   SELECT "day", coalesce(sum("by") FILTER (WHERE "category" = 'todo'), 0),
     coalesce(sum("by") FILTER (WHERE "category" = 'progress'), 0),
     coalesce(sum("by") FILTER (WHERE "category" = 'done'), 0)
   FROM "change" GROUP BY "day""#
);

fn flow(project: i64, count: i64) -> Result<Vec<FlowPoint>> {
    let first = first_day(count);
    let rows: Vec<(i64, i64, i64, i64)> = acloud::db::statement(FLOW)
        .bind(project)
        .bind(first)
        .bind(access::sight()?)
        .bind(zone::offset())
        .rows()?;
    let changes: HashMap<i64, [i64; 3]> = rows
        .into_iter()
        .map(|(day, todo, progress, done)| (day, [todo, progress, done]))
        .collect();
    let mut held = [0; 3];
    Ok((first..first + count)
        .map(|day| {
            for (sum, by) in held.iter_mut().zip(changes.get(&day).unwrap_or(&[0; 3])) {
                *sum += by;
            }
            let [todo, progress, done] = held;
            FlowPoint {
                at: day * DAY,
                todo,
                progress,
                done,
            }
        })
        .collect())
}

const THROUGHPUT: &str = concat!(
    r#"SELECT "day", count(*) FILTER (WHERE "created"),
     count(*) FILTER (WHERE NOT "created")
   FROM (SELECT ("created_at" + $4) / 86400 AS "day", true AS "created" FROM "issue" i
       WHERE "project_id" = $1 AND "created_at" >= $2 * 86400 - $4"#,
    seen!("i", "$3"),
    r#"
     UNION ALL SELECT ("resolved_at" + $4) / 86400, false FROM "issue" i
       WHERE "project_id" = $1 AND "resolved_at" >= $2 * 86400 - $4"#,
    seen!("i", "$3"),
    r#") c
   GROUP BY "day""#
);

fn throughput(project: i64, count: i64) -> Result<Vec<ThroughputPoint>> {
    let first = first_day(count);
    let rows: Vec<(i64, i64, i64)> = acloud::db::statement(THROUGHPUT)
        .bind(project)
        .bind(first)
        .bind(access::sight()?)
        .bind(zone::offset())
        .rows()?;
    let found: HashMap<i64, (i64, i64)> = rows
        .into_iter()
        .map(|(day, created, resolved)| (day, (created, resolved)))
        .collect();
    Ok((first..first + count)
        .map(|day| {
            let (created, resolved) = found.get(&day).copied().unwrap_or((0, 0));
            ThroughputPoint {
                at: day * DAY,
                created,
                resolved,
            }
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
            id: s.id.get(),
            sprint: s.name,
            committed: s.committed_points.unwrap_or(0.0),
            completed: s.completed_points.unwrap_or(0.0),
        })
        .collect())
}

fn of_sprint(project: i64, asked: &ReportAsked) -> Result<Report> {
    let sprint = sprint_of(project, asked.sprint)?;
    let issues = match &sprint {
        Some(sprint) => held(sprint)?,
        None => Vec::new(),
    };
    let done = issues.iter().filter(|i| i.resolved_at.is_some()).count();
    let carried = match &sprint {
        Some(sprint) => insight::carried(sprint, &issues)?,
        None => 0,
    };
    let outcome = match (&sprint, asked.kind.as_str()) {
        (Some(sprint), "sprint") => Some(insight::outcome(sprint, &issues)?),
        _ => None,
    };
    Ok(Report {
        sprint_done: done as i64,
        sprint_open: (issues.len() - done) as i64 + carried,
        burndown: match &sprint {
            Some(sprint) => burndown(sprint, &issues)?,
            None => Vec::new(),
        },
        sprint: sprint.map(SprintView::from),
        outcome,
        ..Report::default()
    })
}

pub fn report(project: i64, asked: &ReportAsked) -> Result<Report> {
    access::require(project, Level::Viewer)?;
    let days = asked.days.clamp(7, 180);
    let since = zone::here().midnight(first_day(days));
    let nothing = Report::default();
    Ok(match asked.kind.as_str() {
        "burndown" | "burnup" | "sprint" => of_sprint(project, asked)?,
        "velocity" => Report {
            velocity: velocity(project)?,
            ..nothing
        },
        "flow" => Report {
            flow: flow(project, days)?,
            ..nothing
        },
        "throughput" => Report {
            throughput: throughput(project, days)?,
            ..nothing
        },
        "cycle" => Report {
            cycle: Some(insight::cycle(project, since)?),
            ..nothing
        },
        kind @ ("epic" | "version") => Report {
            gathered: Some(gathered::of(project, kind == "epic", asked.sprint)?),
            ..nothing
        },
        "stays" => Report {
            stays: insight::stays(project, since, dates::now())?,
            ..nothing
        },
        "loads" => Report {
            loads: insight::loads(project)?,
            ..nothing
        },
        "tracked" => Report {
            tracked: insight::tracked(project)?,
            ..nothing
        },
        _ => Report {
            flow: flow(project, days)?,
            velocity: velocity(project)?,
            throughput: throughput(project, days)?,
            ..of_sprint(project, asked)?
        },
    })
}
