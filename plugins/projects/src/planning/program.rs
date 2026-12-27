use acloud::prelude::*;

use super::plan::{self, SprintLoad};
use crate::access;
use crate::issue::rows::{self, IssueRow};

const MOST_ISSUES: usize = 500;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Blocker {
    pub issue: i64,
    pub by: i64,
    pub key: String,
    pub sprint_id: Option<i64>,
}

#[acloud::data]
pub struct Program {
    pub sprints: Vec<SprintLoad>,
    pub issues: Vec<IssueRow>,
    pub cut: bool,
    pub blockers: Vec<Blocker>,
}

const PLANNED: &str = concat!(
    r#"SELECT i."id" FROM "sprint" s JOIN "issue" i ON i."sprint_id" = s."id" AND i."project_id" = s."project_id"
    JOIN "issue_type" t ON t."id" = i."type_id"
    WHERE s."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND s."state" <> 'closed'
      AND i."archived_at" IS NULL AND t."level" = 1"#,
    seen!("i", "$2"),
    r#" ORDER BY NOT EXISTS (SELECT 1 FROM "issue_link" l WHERE l."kind" = 'blocks' AND l."to_id" = i."id")
      AND NOT EXISTS (SELECT 1 FROM "issue_link" l WHERE l."kind" = 'blocks' AND l."from_id" = i."id"),
      i."rank", i."id" LIMIT 501"#
);

const BLOCKERS: &str = concat!(
    r#"SELECT l."to_id", b."id", concat(p."key", '-', b."number"), b."sprint_id"
    FROM "issue_link" l JOIN "issue" b ON b."id" = l."from_id" JOIN "project" p ON p."id" = b."project_id"
    WHERE l."to_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND l."kind" = 'blocks'
      AND b."project_id" = ANY(cast(replace(replace(cast($3 AS text), '[', '{'), ']', '}') AS bigint[]))
      AND b."resolved_at" IS NULL AND b."archived_at" IS NULL"#,
    seen!("b", "$2"),
    r#" ORDER BY l."id" LIMIT 1000"#
);

fn blockers(issues: &[i64], projects: &[i64]) -> Result<Vec<Blocker>> {
    let rows: Vec<(i64, i64, String, Option<i64>)> = acloud::db::statement(BLOCKERS)
        .bind(Json(issues.to_vec()))
        .bind(access::sight()?)
        .bind(Json(projects.to_vec()))
        .rows()?;
    let one = |(issue, by, key, sprint_id)| Blocker {
        issue,
        by,
        key,
        sprint_id,
    };
    Ok(rows.into_iter().map(one).collect())
}

pub fn of(projects: &[i64]) -> Result<Program> {
    let statement = acloud::db::statement(PLANNED)
        .bind(Json(projects.to_vec()))
        .bind(access::sight()?);
    let mut planned = super::ids(statement)?;
    let cut = planned.len() > MOST_ISSUES;
    planned.truncate(MOST_ISSUES);
    Ok(Program {
        sprints: plan::sprints(projects)?,
        blockers: blockers(&planned, projects)?,
        issues: rows::load(&planned)?,
        cut,
    })
}
