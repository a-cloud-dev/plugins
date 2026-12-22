use acloud::http::Response;
use acloud::prelude::*;

use crate::dashboard::{self, GadgetData, GadgetInput, GadgetView};
use crate::personal::{self, Work};
use crate::search::filters::{self, FilterInput, FilterView, ShareInput, ShareView};
use crate::search::run::{self, IssueHit, IssuePage};
use crate::transfer::export;

#[acloud::data]
struct SearchQuery {
    #[serde(default)]
    q: String,
    #[serde(default)]
    offset: usize,
}

#[acloud::data]
struct QuickQuery {
    #[serde(default)]
    q: String,
    #[serde(default)]
    limit: Option<usize>,
}

#[acloud::data]
struct Exported {
    #[serde(default)]
    q: String,
}

#[get("/", read_only)]
fn home() -> Result<Json<Work>> {
    personal::work().map(Json)
}

#[get("/search", read_only)]
fn search(query: Query<SearchQuery>) -> Result<Json<IssuePage>> {
    run::search(&query.q, query.offset, 50).map(Json)
}

#[get("/quick", read_only)]
fn quick(query: Query<QuickQuery>) -> Result<Json<Vec<IssueHit>>> {
    run::quick(&query.q, query.limit.unwrap_or(8)).map(Json)
}

#[get("/export", read_only)]
fn export_issues(query: Query<Exported>) -> Result<Response> {
    let text = export::csv(&query.q)?;
    let mut response = Response::new(200, "text/csv; charset=utf-8", text);
    response.headers.push((
        "content-disposition".to_owned(),
        "attachment; filename=\"issues.csv\"".to_owned(),
    ));
    Ok(response)
}

#[get("/dashboard", read_only)]
fn show_dashboard() -> Result<Json<Vec<GadgetData>>> {
    dashboard::list().map(Json)
}

#[post("/dashboard/gadgets")]
fn add_gadget(input: Json<GadgetInput>) -> Result<Json<GadgetView>> {
    dashboard::add(&input).map(Json)
}

#[delete("/dashboard/gadgets/{id}")]
fn delete_gadget(id: i64) -> Result<()> {
    dashboard::remove(id)
}

#[get("/filters", read_only)]
fn list_filters() -> Result<Json<Vec<FilterView>>> {
    filters::list().map(Json)
}

#[post("/filters")]
fn create_filter(input: Json<FilterInput>) -> Result<Json<FilterView>> {
    filters::create(&input).map(Json)
}

#[put("/filters/{id}")]
fn update_filter(id: i64, input: Json<FilterInput>) -> Result<Json<FilterView>> {
    filters::update(id, &input).map(Json)
}

#[delete("/filters/{id}")]
fn delete_filter(id: i64) -> Result<()> {
    filters::remove(id)
}

#[get("/filters/{id}/shares", read_only)]
fn filter_shares(id: i64) -> Result<Json<Vec<ShareView>>> {
    filters::shares(id).map(Json)
}

#[post("/filters/{id}/shares")]
fn share_filter(id: i64, input: Json<ShareInput>) -> Result<Json<Vec<ShareView>>> {
    filters::share(id, input.0).map(Json)
}

#[delete("/filters/{id}/shares/{share}")]
fn unshare_filter(id: i64, share: i64) -> Result<Json<Vec<ShareView>>> {
    filters::unshare(id, share).map(Json)
}
