use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::ids;
use super::scope::{self, Placed};
use super::setup::{self, BoardView};
use super::sprints::SprintView;
use crate::access::{self, Level, Visible};
use crate::dates;
use crate::issue::rows::{self, IssueRow};
use crate::project::boards;
use crate::project::config::{self, ColumnView, TypeView};
use crate::tables::Sprint;

#[derive(Default)]
pub struct Asked {
    pub board: Option<i64>,
    pub quick: Vec<usize>,
}

#[acloud::data]
pub struct Since {
    pub issue: i64,
    pub at: i64,
}

#[acloud::data]
pub struct Board {
    pub since: Vec<Since>,
    pub setup: BoardView,
    pub types: Vec<TypeView>,
    pub placed: Vec<Placed>,
    pub columns: Vec<ColumnView>,
    pub issues: Vec<IssueRow>,
    pub sprints: Vec<SprintView>,
}

const SINCE: &str = r#"SELECT l."issue_id", max(l."at") FROM "status_log" l
    WHERE l."issue_id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint)) GROUP BY l."issue_id""#;

fn since(issues: &[i64]) -> Result<Vec<Since>> {
    let rows: Vec<(i64, i64)> = acloud::db::statement(SINCE)
        .bind(Json(json!(issues)))
        .rows()?;
    Ok(rows
        .into_iter()
        .map(|(issue, at)| Since { issue, at })
        .collect())
}

pub fn active_sprints(project: i64) -> Result<Vec<Sprint>> {
    Sprint::query()
        .filter(Sprint::PROJECT_ID.eq(project))
        .filter(Sprint::STATE.eq("active".to_owned()))
        .order_by("id")
        .all()
}

const IN_SPRINT: &str = concat!(
    r#"SELECT i."id" FROM "issue" i JOIN "issue_type" t ON t."id" = i."type_id"
    JOIN "sprint" s ON s."id" = i."sprint_id"
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$2"),
    r#" AND t."level" > 0 AND s."state" = 'active'
    ORDER BY i."rank", i."id" LIMIT 1000"#
);

const RECENT: &str = concat!(
    r#"SELECT i."id" FROM "issue" i JOIN "issue_type" t ON t."id" = i."type_id"
    WHERE i."project_id" = $1 AND i."archived_at" IS NULL"#,
    seen!("i", "$3"),
    r#" AND t."level" > 0
      AND (i."resolved_at" IS NULL OR i."resolved_at" >= $2)
    ORDER BY i."rank", i."id" LIMIT 1000"#
);

fn board_issues(project: i64, is_scrum: bool) -> Result<Vec<i64>> {
    let statement = match is_scrum {
        true => acloud::db::statement(IN_SPRINT)
            .bind(project)
            .bind(access::sight()?),
        false => acloud::db::statement(RECENT)
            .bind(project)
            .bind(dates::now() - 14 * dates::DAY)
            .bind(access::sight()?),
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
    let sprints = match held.kind == "scrum" {
        true => active_sprints(project)?,
        false => Vec::new(),
    };
    let wanted = if scope::is_plain(&held, &asked.quick) {
        board_issues(project, held.kind == "scrum")?
    } else {
        scope::issues(&held, &found, &asked.quick, &Visible::load()?)?
    };
    let issues = rows::load(&wanted)?;
    let columns = setup::columns(&held, &found)?;
    let shows_age = held.settings.0.card_fields.iter().any(|f| f == "age");
    Ok(Board {
        since: if shows_age {
            since(&wanted)?
        } else {
            Vec::new()
        },
        placed: scope::placed(&held, &found, &columns, &issues)?,
        types: foreign_types(project, &issues)?,
        setup: setup::view(&held),
        columns,
        issues,
        sprints: sprints.into_iter().map(SprintView::from).collect(),
    })
}
