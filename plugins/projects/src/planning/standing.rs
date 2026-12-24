use acloud::prelude::*;

use crate::{access, dates};

const WEEK: i64 = 7 * 86_400;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct ProjectStanding {
    pub project_id: i64,
    pub open: i64,
    pub resolved: i64,
    pub created: i64,
    pub overdue: i64,
    pub flagged: i64,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct SprintStanding {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub starts_at: i64,
    pub ends_at: i64,
    pub total: i64,
    pub done: i64,
}

#[acloud::data]
pub struct Standing {
    pub projects: Vec<ProjectStanding>,
    pub sprints: Vec<SprintStanding>,
}

const COUNTS: &str = concat!(
    r#"SELECT i."project_id",
      count(*) FILTER (WHERE i."resolved_at" IS NULL),
      count(*) FILTER (WHERE i."resolved_at" >= $3),
      count(*) FILTER (WHERE i."created_at" >= $3),
      count(*) FILTER (WHERE i."resolved_at" IS NULL AND i."due_date" < $4),
      count(*) FILTER (WHERE i."resolved_at" IS NULL AND i."flagged_at" IS NOT NULL)
    FROM "issue" i
    WHERE i."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#" GROUP BY i."project_id""#
);

const SPRINTS: &str = concat!(
    r#"SELECT s."id", s."project_id", s."name", coalesce(s."starts_at", 0), coalesce(s."ends_at", 0),
      count(i."id"), count(i."resolved_at")
    FROM "sprint" s LEFT JOIN "issue" i ON i."sprint_id" = s."id" AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#" WHERE s."state" = 'active'
      AND s."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
    GROUP BY s."id", s."project_id", s."name", s."starts_at", s."ends_at" ORDER BY s."ends_at", s."id" LIMIT 200"#
);

type Counted = (i64, i64, i64, i64, i64, i64);
type Running = (i64, i64, String, i64, i64, i64, i64);

pub fn of(projects: &[i64]) -> Result<Standing> {
    let sight = access::sight()?;
    let now = dates::now();
    let counts: Vec<Counted> = acloud::db::statement(COUNTS)
        .bind(Json(projects.to_vec()))
        .bind(sight.clone())
        .bind(now - WEEK)
        .bind(dates::date_text(now))
        .rows()?;
    let running: Vec<Running> = acloud::db::statement(SPRINTS)
        .bind(Json(projects.to_vec()))
        .bind(sight)
        .rows()?;
    let of_project = |(project_id, open, resolved, created, overdue, flagged)| ProjectStanding {
        project_id,
        open,
        resolved,
        created,
        overdue,
        flagged,
    };
    let of_sprint = |(id, project_id, name, starts_at, ends_at, total, done)| SprintStanding {
        id,
        project_id,
        name,
        starts_at,
        ends_at,
        total,
        done,
    };
    Ok(Standing {
        projects: counts.into_iter().map(of_project).collect(),
        sprints: running.into_iter().map(of_sprint).collect(),
    })
}
