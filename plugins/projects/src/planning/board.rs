use acloud::prelude::*;

use super::ids;
use super::sprints::SprintView;
use crate::access::{self, Level};
use crate::issue::rows::{self, IssueRow};
use crate::project::config::{self, ColumnView};
use crate::tables::Sprint;
use crate::{dates, planning::releases::epic_progress};

pub use crate::planning::releases::EpicProgress;

#[acloud::data]
pub struct Board {
    pub columns: Vec<ColumnView>,
    pub issues: Vec<IssueRow>,
    pub sprint: Option<SprintView>,
}

#[acloud::data]
pub struct Backlog {
    pub issues: Vec<IssueRow>,
    pub epics: Vec<IssueRow>,
    pub sprints: Vec<SprintView>,
}

#[acloud::data]
pub struct Roadmap {
    pub epics: Vec<IssueRow>,
    pub progress: Vec<EpicProgress>,
}

pub fn active_sprint(project: i64) -> Result<Option<Sprint>> {
    Sprint::query()
        .filter(Sprint::PROJECT_ID.eq(project))
        .filter(Sprint::STATE.eq("active".to_owned()))
        .first()
}

const IN_SPRINT: &str = r#"SELECT i."id" FROM "issue" i JOIN "issue_type" t ON t."id" = i."type_id"
    WHERE i."project_id" = $1 AND t."level" > 0 AND i."sprint_id" = $2
    ORDER BY i."rank", i."id" LIMIT 1000"#;

const RECENT: &str = r#"SELECT i."id" FROM "issue" i JOIN "issue_type" t ON t."id" = i."type_id"
    WHERE i."project_id" = $1 AND t."level" > 0
      AND (i."resolved_at" IS NULL OR i."resolved_at" >= $2)
    ORDER BY i."rank", i."id" LIMIT 1000"#;

fn board_issues(project: i64, is_scrum: bool, sprint: Option<i64>) -> Result<Vec<i64>> {
    let statement = match (is_scrum, sprint) {
        (true, Some(sprint)) => acloud::db::statement(IN_SPRINT).bind(project).bind(sprint),
        (true, None) => return Ok(Vec::new()),
        (false, _) => acloud::db::statement(RECENT)
            .bind(project)
            .bind(dates::now() - 14 * dates::DAY),
    };
    ids(statement)
}

pub fn board(project: i64) -> Result<Board> {
    let (found, _) = access::project(project, Level::Viewer)?;
    let sprint = active_sprint(project)?;
    let statuses = config::statuses(project)?;
    let wanted = board_issues(
        project,
        found.kind == "scrum",
        sprint.as_ref().map(|s| s.id.get()),
    )?;
    Ok(Board {
        columns: config::columns(project, &statuses)?,
        issues: rows::load(&wanted)?,
        sprint: sprint.map(SprintView::from),
    })
}

pub fn backlog(project: i64) -> Result<Backlog> {
    access::require(project, Level::Viewer)?;
    let open = ids(acloud::db::statement(
        r#"SELECT i."id" FROM "issue" i JOIN "issue_type" t ON t."id" = i."type_id"
           LEFT JOIN "sprint" s ON s."id" = i."sprint_id"
           WHERE i."project_id" = $1 AND t."level" > 0
             AND (i."resolved_at" IS NULL OR s."state" = 'active')
           ORDER BY i."rank", i."id" LIMIT 2000"#,
    )
    .bind(project))?;
    let epics = ids(acloud::db::statement(
        r#"SELECT i."id" FROM "issue" i JOIN "issue_type" t ON t."id" = i."type_id"
           WHERE i."project_id" = $1 AND t."level" = 0
           ORDER BY i."rank", i."id" LIMIT 500"#,
    )
    .bind(project))?;
    let sprints = Sprint::query()
        .filter(Sprint::PROJECT_ID.eq(project))
        .filter(Sprint::STATE.ne("closed".to_owned()))
        .order_by("id")
        .all()?;
    Ok(Backlog {
        issues: rows::load(&open)?,
        epics: rows::load(&epics)?,
        sprints: sprints.into_iter().map(SprintView::from).collect(),
    })
}

pub fn roadmap(project: i64) -> Result<Roadmap> {
    access::require(project, Level::Viewer)?;
    let epics = ids(acloud::db::statement(
        r#"SELECT i."id" FROM "issue" i JOIN "issue_type" t ON t."id" = i."type_id"
           WHERE i."project_id" = $1 AND t."level" = 0
           ORDER BY COALESCE(i."start_date", i."due_date", '9999'), i."rank", i."id" LIMIT 200"#,
    )
    .bind(project))?;
    Ok(Roadmap {
        epics: rows::load(&epics)?,
        progress: epic_progress(project)?,
    })
}
