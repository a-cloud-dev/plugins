use acloud::prelude::*;

use super::ids;
use super::scope::{self, Placed};
use super::setup::{self, BoardView};
use super::sprints::SprintView;
use crate::access::{self, Level, Visible};
use crate::issue::rows::{self, IssueRow};
use crate::project::boards;
use crate::project::config::{self, ColumnView, TypeView};
use crate::tables::Sprint;
use crate::{dates, planning::releases::epic_progress};

pub use crate::planning::releases::EpicProgress;

#[derive(Default)]
pub struct Asked {
    pub board: Option<i64>,
    pub quick: Vec<usize>,
}

#[acloud::data]
pub struct Board {
    pub setup: BoardView,
    pub types: Vec<TypeView>,
    pub placed: Vec<Placed>,
    pub columns: Vec<ColumnView>,
    pub issues: Vec<IssueRow>,
    pub sprint: Option<SprintView>,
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

fn foreign_types(project: i64, issues: &[IssueRow]) -> Result<Vec<TypeView>> {
    let mut others: Vec<i64> = issues.iter().map(|issue| issue.project_id).collect();
    others.sort_unstable();
    others.dedup();
    others.retain(|id| *id != project);
    if others.is_empty() {
        return Ok(Vec::new());
    }
    config::type_views(&others)
}

pub fn board(project: i64, asked: &Asked) -> Result<Board> {
    let (found, _) = access::project(project, Level::Viewer)?;
    let held = boards::one(project, asked.board)?;
    let sprint = match held.kind == "scrum" {
        true => active_sprint(project)?,
        false => None,
    };
    let wanted = if scope::is_plain(&held, &asked.quick) {
        let sprint = sprint.as_ref().map(|s| s.id.get());
        board_issues(project, held.kind == "scrum", sprint)?
    } else {
        scope::issues(&held, &found, &asked.quick, &Visible::load()?)?
    };
    let issues = rows::load(&wanted)?;
    let columns = setup::columns(&held, &found)?;
    Ok(Board {
        placed: scope::placed(&held, &found, &columns, &issues)?,
        types: foreign_types(project, &issues)?,
        setup: setup::view(&held),
        columns,
        issues,
        sprint: sprint.map(SprintView::from),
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
