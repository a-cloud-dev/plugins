use acloud::prelude::*;

use super::{Found, WEEKS};
use crate::access::Visible;
use crate::dates::{self, DAY};
use crate::planning::overview;
use crate::search::run;
use crate::zone;

#[acloud::data]
pub struct Days {
    pub at: i64,
    pub issues: i64,
    pub days: Option<f64>,
}

#[acloud::data]
pub struct Stayed {
    pub status: String,
    pub issues: i64,
    pub days: f64,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Ahead {
    pub id: i64,
    pub name: String,
    pub project: String,
    pub project_key: String,
    pub date: Option<String>,
    pub issues: i64,
    pub done: i64,
}

fn since() -> i64 {
    zone::here().midnight(super::first_day())
}

fn tenth(days: f64) -> f64 {
    (days * 10.0).round() / 10.0
}

fn weekly(found: &[(i64, i64, f64)]) -> Vec<Days> {
    let first = super::first_day();
    let week = |at: i64| {
        let held = found.iter().find(|(week, ..)| *week == at);
        Days {
            at: (first + at * 7) * DAY,
            issues: held.map_or(0, |(_, issues, _)| *issues),
            days: held.map(|(.., days)| tenth(*days)),
        }
    };
    (0..WEEKS).map(week).collect()
}

pub fn ages(query: &str, visible: &Visible) -> Result<Found> {
    let days = weekly(&run::ages(query, since(), zone::here().now, visible)?);
    Ok(Found {
        total: days.last().map_or(0, |week| week.issues),
        days,
        ..Found::default()
    })
}

pub fn solved(query: &str, visible: &Visible) -> Result<Found> {
    let days = weekly(&run::solved(query, since(), visible)?);
    Ok(Found {
        total: days.iter().map(|week| week.issues).sum(),
        days,
        ..Found::default()
    })
}

pub fn stays(query: &str, visible: &Visible) -> Result<Found> {
    let found = run::staying(query, since(), dates::now(), visible)?.into_iter();
    let stays: Vec<Stayed> = found
        .map(|(status, issues, days)| Stayed {
            status,
            issues,
            days: tenth(days),
        })
        .collect();
    Ok(Found {
        total: stays.len() as i64,
        stays,
        ..Found::default()
    })
}

pub fn releases(query: &str, visible: &Visible) -> Result<Found> {
    let found = run::ahead(query, visible)?.into_iter();
    let ahead = found.map(
        |(id, name, project, project_key, date, issues, done)| Ahead {
            id,
            name,
            project,
            project_key,
            date,
            issues,
            done,
        },
    );
    let ahead: Vec<Ahead> = ahead.collect();
    Ok(Found {
        total: ahead.len() as i64,
        ahead,
        ..Found::default()
    })
}

pub fn activity(query: &str, visible: &Visible) -> Result<Found> {
    let issues = run::latest(query, visible)?.into_iter();
    let changes = overview::changes_of(issues.map(|(id,)| id).collect())?;
    Ok(Found {
        total: changes.len() as i64,
        changes,
        ..Found::default()
    })
}
