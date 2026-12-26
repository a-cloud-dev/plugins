use acloud::prelude::*;

use super::ids;
use super::sprints::SprintView;
use crate::access::{self, Level};
use crate::dates::{self, DAY};
use crate::issue::rows::{self, IssueRow};
use crate::tables::{FixVersion, Sprint};

const MOST_DATED: usize = 400;
const MOST_UNDATED: i64 = 100;
const WEEK: &str = "week";

#[acloud::data]
pub struct CalendarOpen {
    #[serde(default)]
    pub view: String,
    #[serde(default)]
    pub day: String,
    #[serde(default)]
    pub issue: String,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub date: String,
    pub released: bool,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Calendar {
    pub view: String,
    pub day: String,
    pub issues: Vec<IssueRow>,
    pub cut: bool,
    pub undated: Vec<IssueRow>,
    pub undated_total: i64,
    pub sprints: Vec<SprintView>,
    pub releases: Vec<Release>,
}

const DATED: &str = concat!(
    r#"SELECT i."id" FROM "issue" i
    WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND i."archived_at" IS NULL
      AND coalesce(i."start_date", i."due_date") <= $4 AND coalesce(i."due_date", i."start_date") >= $3"#,
    seen!("i", "$2"),
    r#" ORDER BY i."priority" DESC, i."due_date", i."id" LIMIT $5"#
);

const UNDATED: &str = concat!(
    r#"SELECT i."id" FROM "issue" i
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL AND i."resolved_at" IS NULL
      AND i."due_date" IS NULL AND i."start_date" IS NULL"#,
    seen!("i", "$2"),
    r#" ORDER BY i."rank", i."id" LIMIT $3"#
);

const UNDATED_COUNT: &str = concat!(
    r#"SELECT count(*) FROM "issue" i
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL AND i."resolved_at" IS NULL
      AND i."due_date" IS NULL AND i."start_date" IS NULL"#,
    seen!("i", "$2")
);

fn span(view: &str, day: i64) -> (i64, i64) {
    let before = |at: i64| dates::start_of_week(at) - DAY * 2;
    match view {
        WEEK => (before(day), dates::start_of_week(day) + DAY * 8),
        _ => (
            before(dates::start_of_month(day, 0)),
            dates::start_of_month(day, 1) + DAY * 14,
        ),
    }
}

fn dated(projects: &[i64], from: &str, until: &str) -> Result<(Vec<IssueRow>, bool)> {
    let found = acloud::db::statement(DATED)
        .bind(Json(projects.to_vec()))
        .bind(access::sight()?)
        .bind(from.to_owned())
        .bind(until.to_owned())
        .bind(MOST_DATED as i64 + 1);
    let mut found = ids(found)?;
    let cut = found.len() > MOST_DATED;
    found.truncate(MOST_DATED);
    let mut issues = rows::load(&found)?;
    issues.sort_by_key(|issue| {
        (
            issue.start_date.clone().or_else(|| issue.due_date.clone()),
            issue.id,
        )
    });
    Ok((issues, cut))
}

fn undated(project: i64, wanted: bool) -> Result<(Vec<IssueRow>, i64)> {
    let counted: Option<(i64,)> = acloud::db::statement(UNDATED_COUNT)
        .bind(project)
        .bind(access::sight()?)
        .one()?;
    let total = counted.map_or(0, |(total,)| total);
    if !wanted || total == 0 {
        return Ok((Vec::new(), total));
    }
    let found = acloud::db::statement(UNDATED)
        .bind(project)
        .bind(access::sight()?)
        .bind(MOST_UNDATED);
    Ok((rows::load(&ids(found)?)?, total))
}

fn sprints(projects: &[i64], from: i64, until: i64) -> Result<Vec<SprintView>> {
    let found = Sprint::query()
        .filter(Sprint::PROJECT_ID.is_in(projects.to_vec()))
        .filter(Sprint::STARTS_AT.lt(until + DAY))
        .filter(Sprint::ENDS_AT.gt(from))
        .order_by("starts_at")
        .all()?;
    Ok(found.into_iter().map(SprintView::from).collect())
}

fn releases(projects: &[i64], from: &str, until: &str) -> Result<Vec<Release>> {
    let found = FixVersion::query()
        .filter(FixVersion::PROJECT_ID.is_in(projects.to_vec()))
        .filter(FixVersion::RELEASE_DATE.ge(from.to_owned()))
        .filter(FixVersion::RELEASE_DATE.le(until.to_owned()))
        .filter(FixVersion::ARCHIVED.eq(false))
        .order_by("release_date")
        .all()?;
    let one = |version: FixVersion| Release {
        id: version.id.get(),
        project_id: version.project_id,
        date: version.release_date.unwrap_or_default(),
        name: version.name,
        released: version.released,
    };
    Ok(found.into_iter().map(one).collect())
}

pub fn of(project: i64, open: &CalendarOpen) -> Result<Calendar> {
    let view = if open.view == WEEK { WEEK } else { "month" };
    let calendar = shown(&[project], view, &open.day)?;
    let (undated, undated_total) = undated(project, view == WEEK)?;
    Ok(Calendar {
        undated,
        undated_total,
        ..calendar
    })
}

pub fn over(projects: &[i64], day: &str) -> Result<Calendar> {
    shown(projects, "month", day)
}

fn shown(projects: &[i64], view: &str, day: &str) -> Result<Calendar> {
    for project in projects {
        access::require(*project, Level::Viewer)?;
    }
    let day = dates::parse_date(day)
        .filter(|day| dates::is_usual(*day))
        .unwrap_or_else(crate::zone::clock);
    let (from, until) = span(view, day);
    let (first, last) = (dates::date_text(from), dates::date_text(until));
    let (issues, cut) = dated(projects, &first, &last)?;
    Ok(Calendar {
        view: view.to_owned(),
        day: dates::date_text(day),
        issues,
        cut,
        undated: Vec::new(),
        undated_total: 0,
        sprints: sprints(projects, from, until)?,
        releases: releases(projects, &first, &last)?,
    })
}
