use acloud::prelude::*;

use crate::access::{self, Visible};
use crate::issue::rows::{self, IssueRow};
use crate::planning::ids;
use crate::project::directory::{self, ProjectView};
use crate::search::filters::{self, FilterView};

const ASSIGNED_LIMIT: usize = 50;
const RECENT_LIMIT: usize = 10;

#[acloud::data]
pub struct Work {
    pub assigned: Vec<IssueRow>,
    pub recent: Vec<IssueRow>,
    pub projects: Vec<ProjectView>,
    pub filters: Vec<FilterView>,
}

pub fn assigned_ids(visible: &Visible, offset: usize, limit: usize) -> Result<Vec<i64>> {
    ids(acloud::db::statement(
        concat!(r#"SELECT i."id" FROM "issue" i
           WHERE i."assignee_id" = $2 AND i."resolved_at" IS NULL AND i."archived_at" IS NULL
             AND i."project_id" IN (SELECT cast(jsonb_array_elements_text($1 -> 'projects') AS bigint))"#, seen!("i", "$1"), r#"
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
             AND i."project_id" IN (SELECT cast(jsonb_array_elements_text($1 -> 'projects') AS bigint))"#, seen!("i", "$1"), r#"
           ORDER BY v."viewed_at" DESC, v."id" DESC LIMIT $3"#),
    )
    .bind(visible.sight())
    .bind(access::person())
    .bind(RECENT_LIMIT as i64))
}

pub fn work() -> Result<Work> {
    let visible = Visible::load()?;
    let assigned = assigned_ids(&visible, 0, ASSIGNED_LIMIT)?;
    let recent = recent_ids(&visible)?;
    Ok(Work {
        assigned: rows::load(&assigned)?,
        recent: rows::load(&recent)?,
        projects: directory::open()?,
        filters: filters::list()?,
    })
}
