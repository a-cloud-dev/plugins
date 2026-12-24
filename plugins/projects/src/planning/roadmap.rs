use acloud::prelude::*;

use super::releases::{self, EpicProgress};
use crate::access::{self, Level};

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Bar {
    pub id: i64,
    pub key: String,
    pub project_id: i64,
    pub summary: String,
    pub start_date: Option<String>,
    pub due_date: Option<String>,
    pub parent_id: Option<i64>,
    pub sprint_id: Option<i64>,
    pub resolved: bool,
    pub started: bool,
    pub points: Option<f64>,
    pub team_id: Option<i64>,
}

#[acloud::data]
pub struct Ahead {
    pub source: i64,
    pub target: i64,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Milestone {
    pub project_id: i64,
    pub date: String,
    pub name: String,
}

#[acloud::data]
pub struct Roadmap {
    pub epics: Vec<Bar>,
    pub progress: Vec<EpicProgress>,
    pub children: Vec<Bar>,
    pub links: Vec<Ahead>,
    pub milestones: Vec<Milestone>,
}

const EPICS: &str = concat!(
    r#"SELECT jsonb_build_object('id', i."id", 'key', concat(p."key", '-', i."number"),
      'projectId', i."project_id",
      'summary', i."summary", 'startDate', i."start_date", 'dueDate', i."due_date", 'parentId', i."parent_id",
      'sprintId', i."sprint_id", 'resolved', i."resolved_at" IS NOT NULL,
      'started', w."category" = 'progress', 'points', i."points", 'teamId', i."team_id")
    FROM "issue" i JOIN "project" p ON p."id" = i."project_id" JOIN "status" w ON w."id" = i."status_id"
    WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
      AND i."type_id" = ANY(ARRAY(SELECT t."id" FROM "issue_type" t WHERE t."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND t."level" = 0))
      AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#"
    ORDER BY i."project_id", COALESCE(i."start_date", i."due_date", '9999'), i."rank", i."id" LIMIT 400"#
);

const CHILDREN: &str = concat!(
    r#"SELECT jsonb_build_object('id', i."id", 'key', concat(p."key", '-', i."number"),
      'projectId', i."project_id",
      'summary', i."summary", 'startDate', i."start_date", 'dueDate', i."due_date", 'parentId', i."parent_id",
      'sprintId', i."sprint_id", 'resolved', i."resolved_at" IS NOT NULL,
      'started', w."category" = 'progress', 'points', i."points", 'teamId', i."team_id")
    FROM (SELECT i.* FROM "issue" i
      WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND i."archived_at" IS NULL
        AND i."parent_id" = ANY(ARRAY(SELECT e."id" FROM "issue" e
          WHERE e."type_id" = ANY(ARRAY(SELECT t."id" FROM "issue_type" t WHERE t."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND t."level" = 0))
            AND e."archived_at" IS NULL"#,
    seen!("e", "$2"),
    r#"))"#,
    seen!("i", "$2"),
    r#" ORDER BY i."resolved_at" IS NOT NULL, i."rank", i."id" LIMIT 1000) i
    JOIN "project" p ON p."id" = i."project_id" JOIN "status" w ON w."id" = i."status_id"
    ORDER BY i."resolved_at" IS NOT NULL, i."rank", i."id""#
);

const AHEAD: &str = concat!(
    r#"SELECT l."from_id", l."to_id" FROM "issue_link" l
    JOIN "issue" a ON a."id" = l."from_id" JOIN "issue" b ON b."id" = l."to_id"
    WHERE a."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))"#,
    seen!("a", "$2"),
    r#" AND b."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))"#,
    seen!("b", "$2"),
    r#" AND l."kind" = 'blocks'
    ORDER BY l."id" LIMIT 1000"#
);

const MILESTONES: &str = r#"SELECT "project_id", "release_date", "name" FROM "fix_version"
    WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
      AND NOT "archived" AND "release_date" IS NOT NULL
    ORDER BY "release_date", "id" LIMIT 100"#;

fn bars(text: &'static str, projects: &[i64]) -> Result<Vec<Bar>> {
    let rows: Vec<(Json<Bar>,)> = acloud::db::statement(text)
        .bind(Json(projects.to_vec()))
        .bind(access::sight()?)
        .rows()?;
    Ok(rows.into_iter().map(|(Json(bar),)| bar).collect())
}

fn milestones(projects: &[i64]) -> Result<Vec<Milestone>> {
    let rows: Vec<(i64, String, String)> = acloud::db::statement(MILESTONES)
        .bind(Json(projects.to_vec()))
        .rows()?;
    let one = |(project_id, date, name)| Milestone {
        project_id,
        date,
        name,
    };
    Ok(rows.into_iter().map(one).collect())
}

pub fn of(projects: &[i64]) -> Result<Roadmap> {
    for project in projects {
        access::require(*project, Level::Viewer)?;
    }
    let ahead: Vec<(i64, i64)> = acloud::db::statement(AHEAD)
        .bind(Json(projects.to_vec()))
        .bind(access::sight()?)
        .rows()?;
    Ok(Roadmap {
        epics: bars(EPICS, projects)?,
        progress: releases::epic_progress(projects)?,
        children: bars(CHILDREN, projects)?,
        links: ahead
            .into_iter()
            .map(|(source, target)| Ahead { source, target })
            .collect(),
        milestones: milestones(projects)?,
    })
}
