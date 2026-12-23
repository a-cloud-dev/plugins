use acloud::blobs::Blob;
use acloud::http::Response;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::issue::bulk::{self, Bulk, BulkResult};
use crate::issue::copy::{self, CopyInput};
use crate::issue::create::{self, Draft};
use crate::issue::detail::{self, Detail};
use crate::issue::movement::{self, MoveTo};
use crate::issue::patch::{self, Patch};
use crate::issue::relocate::{self, RelocateInput};
use crate::issue::worklogs::{self, WorklogInput};
use crate::issue::{self, attach, comments, links, picks, reactions, votes, watch};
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
    #[serde(default)]
    audience: Option<i32>,
}

#[acloud::data]
struct Reacting {
    sign: String,
    given: bool,
}

#[acloud::data]
struct LinkBody {
    issue: String,
    kind: String,
}

#[acloud::data]
struct Watching {
    watching: bool,
    #[serde(default)]
    person: Option<String>,
}

#[acloud::data]
struct Voting {
    voted: bool,
}

fn made(made: &issue::Loaded) -> Result<Json<Created>> {
    Ok(Json(Created {
        id: made.issue.id.get(),
        key: format!("{}-{}", made.project.key, made.issue.number),
    }))
}

fn shown(loaded: &issue::Loaded) -> Result<Json<Detail>> {
    detail::of(loaded).map(Json)
}

fn again(id: i64) -> Result<Json<Detail>> {
    detail::show(id).map(Json)
}

#[post("/{project}/issues")]
fn create_issue(project: String, input: Json<Draft>) -> Result<Json<Created>> {
    made(&create::create(resolve(&project)?, &input)?)
}

#[get("/{project}/issues", read_only)]
fn list_issues(project: String, query: Query<Listing>) -> Result<Json<IssuePage>> {
    let id = resolve(&project)?;
    let key = crate::project::directory::view(id)?.key;
    let scoped = crate::search::within(&key, &query.q)?;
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
    comments::add(id, &input.body, input.audience)?;
    again(id)
}

#[put("/comment/{id}")]
fn edit_comment(id: i64, input: Json<CommentBody>) -> Result<Json<Detail>> {
    again(comments::edit(id, &input.body)?)
}

#[post("/comment/{id}/answers")]
fn answer_comment(id: i64, input: Json<CommentBody>) -> Result<Json<Detail>> {
    again(comments::answer(id, &input.body, input.audience)?)
}

#[put("/comment/{id}/reaction")]
fn react_to_comment(id: i64, input: Json<Reacting>) -> Result<Json<Detail>> {
    again(reactions::set(id, &input.sign, input.given)?)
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

#[get("/issue/{id}/picks", read_only)]
fn show_picks(id: i64) -> Result<Json<picks::Picks>> {
    picks::of(id).map(Json)
}

#[put("/issue/{id}/watch")]
fn set_watching(id: i64, input: Json<Watching>) -> Result<()> {
    watch::set(id, input.person.as_deref(), input.watching)
}

#[put("/issue/{id}/vote")]
fn set_voting(id: i64, input: Json<Voting>) -> Result<Json<Detail>> {
    votes::set(id, input.voted)?;
    again(id)
}

#[post("/issue/{id}/copy")]
fn copy_issue(id: i64, input: Json<CopyInput>) -> Result<Json<Created>> {
    made(&copy::run(id, &input)?)
}

#[post("/issue/{id}/project")]
fn relocate_issue(id: i64, input: Json<RelocateInput>) -> Result<Json<Created>> {
    made(&relocate::run(id, &input)?)
}

#[post("/issue/{id}/attachments")]
fn add_attachment(id: i64, body: Blob) -> Result<Json<Detail>> {
    attach::attach(id, vec![body])?;
    again(id)
}

#[get("/attachment/{id}", read_only)]
fn read_attachment(id: i64) -> Result<Response> {
    let file = attach::content(id)?;
    let mut response = Response::blob(file.id, &file.media_type);
    let name = file.name.replace(['"', '\\', '\r', '\n'], "_");
    response.headers.push((
        "content-disposition".to_owned(),
        format!("attachment; filename=\"{name}\""),
    ));
    Ok(response)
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
