use acloud::blobs::Blob;
use acloud::prelude::*;

use crate::planning::board::{self, Backlog, Board, Roadmap};
use crate::planning::releases::{self, ReleaseView};
use crate::planning::reports::{self, Report};
use crate::planning::sprints::{self, SprintStart, SprintView};
use crate::project::directory::resolve;
use crate::rules::{self, RuleInput, RuleView};
use crate::transfer::import::{self, ImportResult};

#[acloud::data]
struct Range {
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
struct Renaming {
    name: String,
    #[serde(default)]
    goal: String,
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
}

#[get("/{project}/board", read_only)]
fn show_board(project: String) -> Result<Json<Board>> {
    board::board(resolve(&project)?).map(Json)
}

#[get("/{project}/backlog", read_only)]
fn show_backlog(project: String) -> Result<Json<Backlog>> {
    board::backlog(resolve(&project)?).map(Json)
}

#[get("/{project}/roadmap", read_only)]
fn show_roadmap(project: String) -> Result<Json<Roadmap>> {
    board::roadmap(resolve(&project)?).map(Json)
}

#[get("/{project}/releases", read_only)]
fn show_releases(project: String) -> Result<Json<Vec<ReleaseView>>> {
    releases::list(resolve(&project)?).map(Json)
}

#[get("/{project}/reports", read_only)]
fn show_reports(project: String, query: Query<Range>) -> Result<Json<Report>> {
    let days = query.days.unwrap_or(30);
    reports::report(resolve(&project)?, query.sprint, days).map(Json)
}

#[post("/{project}/sprints")]
fn create_sprint(project: String, input: Json<NewSprintName>) -> Result<Json<SprintView>> {
    sprints::create(resolve(&project)?, input.name.as_deref()).map(Json)
}

#[put("/sprint/{id}")]
fn rename_sprint(id: i64, input: Json<Renaming>) -> Result<Json<SprintView>> {
    sprints::rename(id, &input.name, &input.goal).map(Json)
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

#[delete("/rules/{id}")]
fn delete_rule(id: i64) -> Result<()> {
    rules::remove(id)
}

#[post("/{project}/import")]
fn import_issues(project: String, body: Blob) -> Result<Json<ImportResult>> {
    let id = resolve(&project)?;
    let bytes = body.bytes()?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let text = match acloud::serde_json::from_str::<CsvBody>(&text) {
        Ok(wrapped) => wrapped.csv,
        Err(_) => text,
    };
    import::import(id, &text).map(Json)
}
