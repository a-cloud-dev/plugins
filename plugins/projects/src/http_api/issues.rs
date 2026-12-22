use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::issue::bulk::{self, Bulk, BulkResult};
use crate::issue::create::{self, Draft};
use crate::issue::detail::{self, Detail};
use crate::issue::movement::{self, MoveTo};
use crate::issue::patch::{self, Patch};
use crate::issue::worklogs::{self, WorklogInput};
use crate::issue::{self, attach, comments, links, watch};
use crate::project::directory::resolve;
use crate::search::run::{self, IssuePage};

#[acloud::data]
struct Listing {
    #[serde(default)]
    q: String,
    #[serde(default)]
    offset: usize,
}

#[acloud::data]
struct Created {
    id: i64,
    key: String,
}

#[acloud::data]
struct CommentBody {
    body: Value,
}

#[acloud::data]
struct LinkBody {
    issue: String,
    kind: String,
}

#[acloud::data]
struct Watching {
    watching: bool,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
struct FileBody {
    file_id: String,
}

fn shown(loaded: &issue::Loaded) -> Result<Json<Detail>> {
    detail::of(loaded).map(Json)
}

fn again(id: i64) -> Result<Json<Detail>> {
    detail::show(id).map(Json)
}

#[post("/{project}/issues")]
fn create_issue(project: String, input: Json<Draft>) -> Result<Json<Created>> {
    let made = create::create(resolve(&project)?, &input)?;
    Ok(Json(Created {
        id: made.issue.id.get(),
        key: format!("{}-{}", made.project.key, made.issue.number),
    }))
}

#[get("/{project}/issues", read_only)]
fn list_issues(project: String, query: Query<Listing>) -> Result<Json<IssuePage>> {
    let id = resolve(&project)?;
    let key = crate::project::directory::view(id)?.key;
    let scoped = if query.q.trim().is_empty() {
        format!("project = {key}")
    } else {
        let order = query.q.to_lowercase().find("order by");
        let (filter, order) = query.q.split_at(order.unwrap_or(query.q.len()));
        match filter.trim() {
            "" => format!("project = {key} {order}"),
            filter => format!("project = {key} AND ({filter}) {order}"),
        }
    };
    run::search(&scoped, query.offset, 50).map(Json)
}

#[get("/{project}/issues/{key}")]
fn show_issue(project: String, key: String) -> Result<Json<Detail>> {
    let id = resolve(&project)?;
    let issue = issue::by_key(&key)?;
    let loaded = issue::load(issue, crate::access::Level::Viewer)?;
    if loaded.project.id.get() != id {
        return Err(crate::fail::not_found());
    }
    detail::viewed(issue)?;
    shown(&loaded)
}

#[get("/issue/{id}", read_only)]
fn issue_by_id(id: i64) -> Result<Json<Detail>> {
    again(id)
}

#[patch("/issue/{id}")]
fn patch_issue(id: i64, input: Json<Patch>) -> Result<Json<Detail>> {
    shown(&patch::update(id, &input)?)
}

#[delete("/issue/{id}")]
fn delete_issue(id: i64) -> Result<()> {
    bulk::delete(id)
}

#[post("/issue/bulk")]
fn bulk_edit(input: Json<Bulk>) -> Result<Json<BulkResult>> {
    bulk::run(&input).map(Json)
}

#[post("/issue/{id}/move")]
fn move_issue(id: i64, input: Json<MoveTo>) -> Result<Json<Detail>> {
    shown(&movement::move_issue(id, &input)?)
}

#[post("/issue/{id}/comments")]
fn add_comment(id: i64, input: Json<CommentBody>) -> Result<Json<Detail>> {
    comments::add(id, &input.body)?;
    again(id)
}

#[put("/comment/{id}")]
fn edit_comment(id: i64, input: Json<CommentBody>) -> Result<Json<Detail>> {
    again(comments::edit(id, &input.body)?)
}

#[delete("/comment/{id}")]
fn delete_comment(id: i64) -> Result<()> {
    comments::remove(id)
}

#[post("/issue/{id}/links")]
fn add_link(id: i64, input: Json<LinkBody>) -> Result<Json<Detail>> {
    links::add(id, &input.issue, &input.kind)?;
    again(id)
}

#[delete("/link/{id}")]
fn delete_link(id: i64) -> Result<Json<Detail>> {
    again(links::remove(id)?)
}

#[put("/issue/{id}/watch")]
fn set_watching(id: i64, input: Json<Watching>) -> Result<()> {
    watch::set(id, input.watching)
}

#[post("/issue/{id}/attachments")]
fn add_attachment(id: i64, input: Json<FileBody>) -> Result<Json<Detail>> {
    attach::attach(id, &input.file_id)?;
    again(id)
}

#[delete("/attachment/{id}")]
fn delete_attachment(id: i64) -> Result<Json<Detail>> {
    again(attach::detach(id)?)
}

#[post("/issue/{id}/worklogs")]
fn add_worklog(id: i64, input: Json<WorklogInput>) -> Result<Json<Detail>> {
    worklogs::add(id, &input)?;
    again(id)
}

#[delete("/worklog/{id}")]
fn delete_worklog(id: i64) -> Result<()> {
    worklogs::remove(id)
}
