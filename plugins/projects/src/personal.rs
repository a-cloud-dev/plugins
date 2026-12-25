use acloud::prelude::*;

use crate::access::{self, Visible};
use crate::asked::{self, Asked};
use crate::dates::{self, DAY};
use crate::issue::rows::{self, IssueRow};
use crate::planning::ids;
use crate::project::directory::{self, ProjectView};
use crate::search::filters::{self, FilterView};
use crate::waiting::{self, Waiting};
use crate::zone;

const ASSIGNED_LIMIT: usize = 50;
const RECENT_LIMIT: usize = 10;
const DUE_LIMIT: i64 = 10;
const DUE_DAYS: i64 = 7;

#[acloud::data]
pub struct Work {
    pub assigned: Vec<IssueRow>,
    pub recent: Vec<IssueRow>,
    pub due: Vec<IssueRow>,
    pub waiting: Vec<Waiting>,
    pub approvals: Vec<Asked>,
    pub projects: Vec<ProjectView>,
    pub filters: Vec<FilterView>,
}

pub fn assigned_ids(visible: &Visible, offset: usize, limit: usize) -> Result<Vec<i64>> {
    ids(acloud::db::statement(
        concat!(r#"SELECT i."id" FROM "issue" i
           WHERE i."assignee_id" = $2 AND i."resolved_at" IS NULL AND i."archived_at" IS NULL
             AND i."project_id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#, seen!("i", "$1"), r#"
           ORDER BY i."priority" DESC, i."due_date" ASC NULLS LAST, i."updated_at" DESC, i."id" DESC
           LIMIT $3 OFFSET $4"#),
    )
    .bind(visible.sight())
    .bind(access::person())
    .bind(limit as i64)
    .bind(offset as i64))
}

fn recent_ids(visible: &Visible) -> Result<Vec<i64>> {
    ids(acloud::db::statement(
        concat!(r#"SELECT v."issue_id" FROM "issue_view" v JOIN "issue" i ON i."id" = v."issue_id"
           WHERE v."user_id" = $2 AND i."archived_at" IS NULL
             AND i."project_id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#, seen!("i", "$1"), r#"
           ORDER BY v."viewed_at" DESC, v."id" DESC LIMIT $3"#),
    )
    .bind(visible.sight())
    .bind(access::person())
    .bind(RECENT_LIMIT as i64))
}

fn due_ids(visible: &Visible) -> Result<Vec<i64>> {
    ids(acloud::db::statement(
        concat!(r#"SELECT i."id" FROM "issue" i
           WHERE i."assignee_id" = $2 AND i."resolved_at" IS NULL AND i."archived_at" IS NULL AND i."due_date" <= $3
             AND i."project_id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#, seen!("i", "$1"), r#"
           ORDER BY i."due_date", i."priority" DESC, i."id" LIMIT $4"#),
    )
    .bind(visible.sight())
    .bind(access::person())
    .bind(dates::date_text(zone::clock() + DUE_DAYS * DAY))
    .bind(DUE_LIMIT))
}

pub fn work() -> Result<Work> {
    let visible = Visible::load()?;
    let assigned = assigned_ids(&visible, 0, ASSIGNED_LIMIT)?;
    let recent = recent_ids(&visible)?;
    let due = due_ids(&visible)?;
    let mut every: Vec<i64> = [&assigned[..], &recent, &due].concat();
    every.sort_unstable();
    every.dedup();
    let found = rows::load(&every)?;
    let of = |ids: &[i64]| -> Vec<IssueRow> {
        let row = |id: &i64| found.iter().find(|row| row.id == *id).cloned();
        ids.iter().filter_map(row).collect()
    };
    Ok(Work {
        assigned: of(&assigned),
        recent: of(&recent),
        due: of(&due),
        waiting: waiting::list(&visible)?,
        approvals: asked::list(&visible)?,
        projects: directory::open()?,
        filters: filters::list()?,
    })
}
