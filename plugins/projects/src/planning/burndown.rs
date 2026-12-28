use acloud::prelude::*;

use super::insight;
use crate::access::{self, Level};
use crate::dates::DAY;
use crate::project::workdays::DaysOff;
use crate::secrecy;
use crate::tables::{Issue, Sprint};
use crate::zone;

const MAX_POINTS: i64 = 366;

#[acloud::data]
pub struct BurndownPoint {
    pub at: i64,
    pub remaining: Option<f64>,
    pub ideal: f64,
    pub scope: Option<f64>,
    pub done: Option<f64>,
}

fn day_of(at: i64) -> i64 {
    at.div_euclid(DAY) * DAY
}

fn first_day(sprint: &Sprint, issues: &[Issue]) -> Option<i64> {
    let finished = || issues.iter().filter_map(|issue| issue.resolved_at).min();
    let start = sprint
        .starts_at
        .or_else(|| finished().map(|at| at + zone::offset()))?;
    Some(day_of(start))
}

fn is_early(issue: &Issue, first_day: i64) -> bool {
    let start = first_day - zone::offset();
    issue.resolved_at.is_some_and(|at| at < start)
}

#[acloud::data]
#[derive(Default)]
pub struct Early {
    pub issues: i64,
    pub points: f64,
}

pub fn early(sprint: &Sprint, issues: &[Issue]) -> Early {
    let Some(day) = first_day(sprint, issues) else {
        return Early::default();
    };
    let found = || issues.iter().filter(|issue| is_early(issue, day));
    Early {
        issues: found().count() as i64,
        points: sum(found()),
    }
}

fn sum<'a>(issues: impl Iterator<Item = &'a Issue>) -> f64 {
    issues.filter_map(|issue| issue.points).sum()
}

pub fn points(sprint: &Sprint, issues: &[Issue]) -> Result<Vec<BurndownPoint>> {
    let (Some(first_day), Some(end)) = (first_day(sprint, issues), sprint.ends_at) else {
        return Ok(Vec::new());
    };
    let (before, worked): (Vec<&Issue>, Vec<&Issue>) =
        issues.iter().partition(|issue| is_early(issue, first_day));
    let joined = insight::joined(sprint)?;
    let promised = sprint.committed_points.unwrap_or(0.0) - sum(before.into_iter());
    let committed = promised.max(sum(worked.iter().copied()));
    let clock = zone::here();
    let closed = sprint.completed_at.map(|at| at + clock.offset);
    let known = closed.unwrap_or(i64::MAX).min(clock.local());
    let last = end.max(closed.unwrap_or(end));
    let (project, _) = access::project(sprint.project_id, Level::Viewer)?;
    let off = DaysOff::of(&project);
    let span = off.worked(first_day, end).max(1) as f64;
    let point = |day: i64| {
        let midnight = day + DAY - clock.offset;
        let is_done = |issue: &&Issue| issue.resolved_at.is_some_and(|at| at < midnight);
        let is_in = |issue: &&Issue| joined.get(&issue.id.get()).is_none_or(|at| *at < midnight);
        let done = sum(worked.iter().copied().filter(is_done));
        let scope = sum(worked.iter().copied().filter(is_in));
        let elapsed = (off.worked(first_day, day) as f64 / span).min(1.0);
        let told = |value: f64| (day <= known).then_some(value);
        BurndownPoint {
            at: day,
            remaining: told(scope - done),
            ideal: committed * (1.0 - elapsed),
            scope: told(scope),
            done: told(done),
        }
    };
    let days = (0..MAX_POINTS).map(|n| first_day + n * DAY);
    Ok(days.take_while(|day| *day <= last).map(point).collect())
}

pub fn of(sprint: i64) -> Result<Vec<BurndownPoint>> {
    let Some(sprint) = Sprint::find(Id::from(sprint))? else {
        return Ok(Vec::new());
    };
    access::require(sprint.project_id, Level::Viewer)?;
    points(&sprint, &held(&sprint)?)
}

pub fn held(sprint: &Sprint) -> Result<Vec<Issue>> {
    secrecy::visible(
        Issue::query()
            .filter(Issue::SPRINT_ID.eq(sprint.id.get()))
            .all()?,
    )
}
