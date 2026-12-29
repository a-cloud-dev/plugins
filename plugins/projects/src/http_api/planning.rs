use acloud::blobs::Blob;
use acloud::prelude::*;

use crate::planning::backlog::{self, Backlog, BacklogAsked};
use crate::planning::board::{self, Asked, Board};
use crate::planning::releases::{self, ReleaseView};
use crate::planning::reports::{self, Report, ReportAsked};
use crate::planning::roadmap::{self, Roadmap};
use crate::planning::setup::{self, BoardInput, BoardRef, BoardView};
use crate::planning::sprints::{self, Renaming, SprintStart, SprintView};
use crate::project::directory::resolve;
use crate::rules::{self, RuleInput, RuleView, RunView};
use crate::transfer::import::{self, ImportColumns, ImportPart, ImportResult};

#[acloud::data]
struct Range {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    sprint: Option<i64>,
    #[serde(default)]
    days: Option<i64>,
}

#[acloud::data]
struct NewSprintName {
    #[serde(default)]
    name: Option<String>,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
struct Completion {
    #[serde(default)]
    move_to: Option<i64>,
}

#[acloud::data]
struct CsvBody {
    csv: String,
    #[serde(flatten)]
    part: ImportPart,
}

#[acloud::data]
struct BoardQuery {
    #[serde(default)]
    board: Option<i64>,
    #[serde(default)]
    quick: String,
}

#[get("/{project}/board", read_only)]
fn show_board(project: String, query: Query<BoardQuery>) -> Result<Json<Board>> {
    let quick = query.quick.split('.').filter_map(|at| at.parse().ok());
    let asked = Asked {
        board: query.board,
        quick: quick.collect(),
        most: board::MOST_IN_ANSWER,
    };
    board::board(resolve(&project)?, &asked).map(Json)
}

#[get("/{project}/boards", read_only)]
fn list_boards(project: String) -> Result<Json<Vec<BoardRef>>> {
    setup::list(resolve(&project)?).map(Json)
}

#[post("/{project}/boards")]
fn add_board(project: String, input: Json<BoardInput>) -> Result<Json<BoardView>> {
    setup::add(resolve(&project)?, input.0).map(Json)
}

#[put("/{project}/boards/{id}")]
fn save_board(project: String, id: i64, input: Json<BoardInput>) -> Result<Json<BoardView>> {
    setup::save(resolve(&project)?, id, input.0).map(Json)
}

#[delete("/{project}/boards/{id}")]
fn remove_board(project: String, id: i64) -> Result<()> {
    setup::remove(resolve(&project)?, id)
}

#[get("/{project}/backlog", read_only)]
fn show_backlog(project: String, query: Query<BacklogAsked>) -> Result<Json<Backlog>> {
    backlog::backlog(resolve(&project)?, query.0).map(Json)
}

#[get("/{project}/roadmap", read_only)]
fn show_roadmap(project: String) -> Result<Json<Roadmap>> {
    roadmap::of(&[resolve(&project)?]).map(Json)
}

#[get("/{project}/releases", read_only)]
fn show_releases(project: String) -> Result<Json<Vec<ReleaseView>>> {
    releases::list(&[resolve(&project)?]).map(Json)
}

#[get("/{project}/reports", read_only)]
fn show_reports(project: String, query: Query<Range>) -> Result<Json<Report>> {
    let asked = ReportAsked {
        kind: query.kind.clone(),
        sprint: query.sprint,
        days: query.days.unwrap_or(30),
    };
    reports::report(resolve(&project)?, &asked).map(Json)
}

#[post("/{project}/sprints")]
fn create_sprint(project: String, input: Json<NewSprintName>) -> Result<Json<SprintView>> {
    sprints::create(resolve(&project)?, input.name.as_deref()).map(Json)
}

#[put("/sprint/{id}")]
fn rename_sprint(id: i64, input: Json<Renaming>) -> Result<Json<SprintView>> {
    sprints::rename(id, &input).map(Json)
}

#[post("/sprint/{id}/start")]
fn start_sprint(id: i64, input: Json<SprintStart>) -> Result<Json<SprintView>> {
    sprints::start(id, &input).map(Json)
}

#[post("/sprint/{id}/complete")]
fn complete_sprint(id: i64, input: Json<Completion>) -> Result<Json<SprintView>> {
    sprints::complete(id, input.move_to).map(Json)
}

#[delete("/sprint/{id}")]
fn delete_sprint(id: i64) -> Result<()> {
    sprints::remove(id)
}

#[get("/{project}/rules", read_only)]
fn list_rules(project: String) -> Result<Json<Vec<RuleView>>> {
    rules::list(resolve(&project)?).map(Json)
}

#[post("/{project}/rules")]
fn add_rule(project: String, input: Json<RuleInput>) -> Result<Json<RuleView>> {
    rules::add(resolve(&project)?, &input).map(Json)
}

#[put("/rules/{id}")]
fn change_rule(id: i64, input: Json<RuleInput>) -> Result<Json<RuleView>> {
    rules::change(id, &input).map(Json)
}

#[get("/{project}/rules/runs", read_only)]
fn list_runs(project: String) -> Result<Json<Vec<RunView>>> {
    rules::runs(resolve(&project)?).map(Json)
}

#[delete("/rules/{id}/projects/{project}")]
fn leave_rule(id: i64, project: String) -> Result<()> {
    rules::leave(id, resolve(&project)?)
}

#[post("/rules/{id}/run")]
fn run_rule(id: i64) -> Result<()> {
    rules::begin(id)
}

#[post("/issue/{id}/rules/{rule}")]
fn pick_rule(id: i64, rule: i64) -> Result<()> {
    rules::pick(id, rule)
}

#[delete("/rules/{id}")]
fn delete_rule(id: i64) -> Result<()> {
    rules::remove(id)
}

fn read_import(body: &Blob) -> Result<(String, ImportPart)> {
    let bytes = body.bytes()?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    Ok(match acloud::serde_json::from_str::<CsvBody>(&text) {
        Ok(wrapped) => (wrapped.csv, wrapped.part),
        Err(_) => (text, ImportPart::default()),
    })
}

#[post("/{project}/import/columns")]
fn preview_import(project: String, body: Blob) -> Result<Json<ImportColumns>> {
    let (text, part) = read_import(&body)?;
    import::preview(resolve(&project)?, &text, &part).map(Json)
}

#[post("/{project}/import")]
fn import_issues(project: String, body: Blob) -> Result<Json<ImportResult>> {
    let (text, part) = read_import(&body)?;
    import::import(resolve(&project)?, &text, &part).map(Json)
}
