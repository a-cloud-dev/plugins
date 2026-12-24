use std::collections::{HashMap, HashSet};

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use super::ids;
use crate::access::Visible;
use crate::issue::rows::IssueRow;
use crate::project::config::{self, ColumnView};
use crate::search::{self, run};
use crate::tables::{Board, NamedQuery, Project, Status};

const MOST_CARDS: usize = 1000;

#[acloud::data]
#[derive(Clone)]
pub struct Placed {
    pub issue: i64,
    pub column: Option<i64>,
    pub lane: Option<String>,
    pub colour: Option<String>,
}

const RANKED: &str = r#"SELECT i."id" FROM "issue" i JOIN "issue_type" t ON t."id" = i."type_id"
    WHERE i."id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])) AND t."level" > 0
    ORDER BY i."rank", i."id" LIMIT 1000"#;

fn own(board: &Board, project: &Project) -> Vec<String> {
    let mut parts = Vec::new();
    if !board.settings.0.everywhere {
        parts.push(format!("project = {}", project.key));
    }
    parts.push(if board.kind == "scrum" {
        "sprint in openSprints()".to_owned()
    } else {
        "(resolved is empty OR resolved >= -14d)".to_owned()
    });
    if !board.query.is_empty() {
        parts.push(board.query.clone());
    }
    parts
}

pub fn is_plain(board: &Board, quick: &[usize]) -> bool {
    board.query.is_empty() && !board.settings.0.everywhere && quick.is_empty()
}

pub fn issues(
    board: &Board,
    project: &Project,
    quick: &[usize],
    visible: &Visible,
) -> Result<Vec<i64>> {
    let mut parts = own(board, project);
    let filters = &board.settings.0.quick_filters;
    parts.extend(
        quick
            .iter()
            .filter_map(|at| filters.get(*at).map(|filter| filter.query.clone())),
    );
    let found = run::every(&search::all_of(&parts), visible)?;
    ids(acloud::db::statement(RANKED).bind(Json(json!(found))))
}

fn matched(
    queries: &[NamedQuery],
    board: &Board,
    project: &Project,
    issues: &[IssueRow],
    visible: &Visible,
) -> Result<HashMap<i64, String>> {
    let mut found: HashMap<i64, String> = HashMap::new();
    if issues.is_empty() {
        return Ok(found);
    }
    let shown: HashSet<i64> = issues.iter().map(|issue| issue.id).collect();
    for entry in queries {
        let mut parts = own(board, project);
        parts.push(entry.query.clone());
        for id in run::every(&search::all_of(&parts), visible)? {
            if shown.contains(&id) {
                found.entry(id).or_insert_with(|| entry.name.clone());
            }
        }
    }
    Ok(found)
}

pub fn column_for(columns: &[ColumnView], own: &[Status], theirs: (&str, &str)) -> Option<i64> {
    let (name, category) = theirs;
    let holds = |column: &&ColumnView, fits: &dyn Fn(&Status) -> bool| {
        own.iter()
            .any(|status| column.status_ids.contains(&status.id.get()) && fits(status))
    };
    columns
        .iter()
        .find(|column| holds(column, &|status| status.name.eq_ignore_ascii_case(name)))
        .or_else(|| {
            columns
                .iter()
                .find(|column| holds(column, &|status| status.category == category))
        })
        .map(|column| column.id)
}

pub fn placed(
    board: &Board,
    project: &Project,
    columns: &[ColumnView],
    issues: &[IssueRow],
) -> Result<Vec<Placed>> {
    let visible = Visible::load()?;
    let settings = &board.settings.0;
    let chosen = |by: &str, queries: &[NamedQuery]| match by {
        "query" => matched(queries, board, project, issues, &visible),
        _ => Ok(HashMap::new()),
    };
    let lanes = chosen(&settings.swimlane, &settings.lanes)?;
    let colours = chosen(&settings.colour_by, &settings.colours)?;
    let home = project.id.get();
    let mut others: Vec<i64> = issues.iter().map(|issue| issue.project_id).collect();
    others.sort_unstable();
    others.dedup();
    others.retain(|id| *id != home);
    let theirs = match others.is_empty() {
        true => Vec::new(),
        false => config::status_views(&others)?,
    };
    let own = match others.is_empty() {
        true => Vec::new(),
        false => config::statuses(home)?,
    };
    let column = |issue: &IssueRow| {
        let status = theirs.iter().find(|status| status.id == issue.status_id)?;
        column_for(columns, &own, (&status.name, &status.category))
    };
    Ok(issues
        .iter()
        .map(|issue| Placed {
            issue: issue.id,
            column: column(issue),
            lane: lanes.get(&issue.id).cloned(),
            colour: colours.get(&issue.id).cloned(),
        })
        .filter(|place| place.column.is_some() || place.lane.is_some() || place.colour.is_some())
        .take(MOST_CARDS)
        .collect())
}
