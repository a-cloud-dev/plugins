use std::collections::HashSet;

use acloud::prelude::*;

use super::pace::{self, Pace};
use super::roadmap::{self, Roadmap};
use super::saved;
use super::scenarios::{self, ScenarioView};
use crate::issue::patch::{self, Patch};
use crate::project::directory::{self, ProjectView};
use crate::teams::{self, TeamView};
use crate::{access, dates, fail};

const MOST_PROJECTS: usize = 20;
const FIRST_PROJECTS: usize = 5;
const MOST_MOVES: usize = 200;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct SprintLoad {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub state: String,
    pub starts_at: Option<i64>,
    pub ends_at: Option<i64>,
    pub points: f64,
    pub unsized_issues: i64,
    pub capacity: Option<f64>,
    pub usual: Option<f64>,
}

#[acloud::data]
pub struct PersonLoad {
    pub id: String,
    pub name: String,
    pub points: f64,
    pub issues: i64,
    pub late: i64,
}

#[acloud::data]
pub struct Plan {
    pub projects: Vec<i64>,
    pub roadmap: Roadmap,
    pub sprints: Vec<SprintLoad>,
    pub people: Vec<PersonLoad>,
    pub scenarios: Vec<ScenarioView>,
    pub paces: Vec<Pace>,
    pub teams: Vec<TeamView>,
}

#[acloud::data]
#[derive(Clone)]
pub struct Shift {
    pub id: i64,
    pub start: String,
    pub end: String,
}

const SPRINTS: &str = concat!(
    r#"SELECT jsonb_build_object('id', s."id", 'projectId', s."project_id", 'name', s."name", 'state', s."state",
      'startsAt', s."starts_at", 'endsAt', s."ends_at", 'capacity', s."capacity",
      'points', coalesce((SELECT sum(i."points") FROM "issue" i WHERE i."sprint_id" = s."id" AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#"), 0),
      'unsizedIssues', (SELECT count(*) FROM "issue" i WHERE i."sprint_id" = s."id" AND i."archived_at" IS NULL AND i."points" IS NULL"#,
    seen!("i", "$2"),
    r#"),
      'usual', (SELECT avg(c."completed_points") FROM (SELECT o."completed_points" FROM "sprint" o
        WHERE o."project_id" = s."project_id" AND o."state" = 'closed' AND o."completed_points" IS NOT NULL
        ORDER BY o."completed_at" DESC LIMIT 3) c))
    FROM "sprint" s WHERE s."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND s."state" <> 'closed'
    ORDER BY s."project_id", s."state" <> 'active', COALESCE(s."starts_at", 9999999999), s."id" LIMIT 200"#
);

const PEOPLE: &str = concat!(
    r#"SELECT i."assignee_id", cast(coalesce(sum(i."points"), 0) AS double precision), count(*),
      count(*) FILTER (WHERE i."due_date" < $3)
    FROM "issue" i
    WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
      AND i."archived_at" IS NULL AND i."resolved_at" IS NULL AND i."assignee_id" IS NOT NULL"#,
    seen!("i", "$2"),
    r#" AND (i."sprint_id" = ANY(ARRAY(SELECT s."id" FROM "sprint" s
        WHERE s."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND s."state" = 'active'))
      OR (i."sprint_id" IS NULL AND i."status_id" = ANY(ARRAY(SELECT t."id" FROM "status" t
        WHERE t."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND t."category" = 'progress'))))
    GROUP BY i."assignee_id" ORDER BY 2 DESC, 3 DESC, 1 LIMIT 50"#
);

pub fn sprints(projects: &[i64]) -> Result<Vec<SprintLoad>> {
    let rows: Vec<(Json<SprintLoad>,)> = acloud::db::statement(SPRINTS)
        .bind(Json(projects.to_vec()))
        .bind(access::sight()?)
        .rows()?;
    Ok(rows.into_iter().map(|(Json(load),)| load).collect())
}

fn people(projects: &[i64]) -> Result<Vec<PersonLoad>> {
    let rows: Vec<(String, f64, i64, i64)> = acloud::db::statement(PEOPLE)
        .bind(Json(projects.to_vec()))
        .bind(access::sight()?)
        .bind(dates::date_text(dates::now()))
        .rows()?;
    let names = crate::names::Names::load(rows.iter().map(|(id, ..)| id.clone()))?;
    let one = |(id, points, issues, late): (String, f64, i64, i64)| PersonLoad {
        name: names.of(Some(&id)).unwrap_or_default(),
        id,
        points,
        issues,
        late,
    };
    Ok(rows.into_iter().map(one).collect())
}

pub fn chosen(keys: &str) -> Result<Vec<i64>> {
    if let Ok(plan) = keys.parse() {
        return Ok(saved::one(plan)?.projects);
    }
    let open = directory::open()?;
    let ids = |projects: Vec<&ProjectView>, most: usize| -> Vec<i64> {
        projects.iter().take(most).map(|p| p.id).collect()
    };
    let wanted: Vec<&str> = keys.split(',').filter(|key| !key.is_empty()).collect();
    if !wanted.is_empty() {
        let held = open.iter().filter(|p| wanted.contains(&p.key.as_str()));
        return Ok(ids(held.collect(), MOST_PROJECTS));
    }
    let starred: Vec<&ProjectView> = open.iter().filter(|p| p.starred).collect();
    Ok(match starred.is_empty() {
        true => ids(open.iter().collect(), FIRST_PROJECTS),
        false => ids(starred, MOST_PROJECTS),
    })
}

pub fn of(keys: &str) -> Result<Plan> {
    let projects = chosen(keys)?;
    let roadmap = roadmap::of(&projects)?;
    let known = roadmap.epics.iter().chain(&roadmap.children);
    let seen: HashSet<i64> = known.map(|bar| bar.id).collect();
    Ok(Plan {
        scenarios: scenarios::list(keys, &projects, &seen)?,
        roadmap,
        sprints: sprints(&projects)?,
        people: people(&projects)?,
        paces: pace::of(&projects)?,
        teams: teams::list()?,
        projects,
    })
}

pub fn not_too_many(shifts: &[Shift]) -> Result<()> {
    if shifts.len() > MOST_MOVES {
        return Err(fail::invalid(
            "At most 200 changes at once.",
            "Höchstens 200 Änderungen auf einmal.",
        ));
    }
    Ok(())
}

pub fn apply(shifts: Vec<Shift>) -> Result<()> {
    not_too_many(&shifts)?;
    for shift in shifts {
        let change = Patch {
            start_date: Some(Some(shift.start)),
            due_date: Some(Some(shift.end)),
            ..Patch::default()
        };
        patch::update(shift.id, &change)?;
    }
    Ok(())
}
