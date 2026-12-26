use acloud::http::Response;
use acloud::prelude::*;

use crate::dashboard::change::{self, DashboardChange, GadgetInput};
use crate::dashboard::{self, DashboardView, GadgetData, GadgetView};
use crate::fail;
use crate::personal::{self, Work};
use crate::quiet::{self, Choices};
use crate::search::filters::{self, FilterInput, FilterView};
use crate::search::run::{self, IssueHit, IssuePage};
use crate::search::subscriptions::{self, Subscribed};
use crate::shares::{self, ShareInput, ShareView};
use crate::transfer::export;

const LONGEST_ANSWER: usize = 1_000_000;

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
struct DashboardQuery {
    #[serde(default)]
    id: Option<i64>,
}

#[acloud::data]
struct Exported {
    #[serde(default)]
    q: String,
    #[serde(default)]
    fields: String,
}

#[get("/", read_only)]
fn home() -> Result<Json<Work>> {
    personal::work().map(Json)
}

#[get("/quiet", read_only)]
fn show_quiet() -> Result<Json<Choices>> {
    quiet::mine().map(Json)
}

#[put("/quiet")]
fn change_quiet(input: Json<Choices>) -> Result<Json<Choices>> {
    quiet::choose(&input).map(Json)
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
    let text = match query.fields.as_str() {
        "all" => export::whole(&query.q)?,
        _ => export::csv(&query.q)?,
    };
    if text.len() > LONGEST_ANSWER {
        return Err(fail::invalid(
            "The file is too large for one answer. Narrow the search or export it on the page.",
            "Die Datei ist zu groß für eine Antwort. Bitte die Suche eingrenzen oder auf der Seite exportieren.",
        ));
    }
    let mut response = Response::new(200, "text/csv; charset=utf-8", text);
    response.headers.push((
        "content-disposition".to_owned(),
        "attachment; filename=\"issues.csv\"".to_owned(),
    ));
    Ok(response)
}

#[get("/dashboards", read_only)]
fn list_dashboards() -> Result<Json<Vec<DashboardView>>> {
    dashboard::all().map(Json)
}

#[post("/dashboards")]
fn change_dashboard(input: Json<DashboardChange>) -> Result<Json<Vec<DashboardView>>> {
    change::apply(input.0)?;
    dashboard::all().map(Json)
}

#[get("/dashboard", read_only)]
fn show_dashboard(query: Query<DashboardQuery>) -> Result<Json<Vec<GadgetData>>> {
    let chosen = dashboard::chosen(&dashboard::all()?, query.id)?;
    dashboard::gadgets(chosen).map(Json)
}

#[post("/dashboard/gadgets")]
fn add_gadget(input: Json<GadgetInput>) -> Result<Json<GadgetView>> {
    change::add_gadget(None, &input).map(Json)
}

#[delete("/dashboard/gadgets/{id}")]
fn delete_gadget(id: i64) -> Result<()> {
    change::remove_gadget(id)
}

#[get("/dashboards/{id}/shares", read_only)]
fn dashboard_shares(id: i64) -> Result<Json<Vec<ShareView>>> {
    shares::list("dashboard", id).map(Json)
}

#[post("/dashboards/{id}/shares")]
fn share_dashboard(id: i64, input: Json<ShareInput>) -> Result<Json<Vec<ShareView>>> {
    shares::add("dashboard", id, input.0).map(Json)
}

#[delete("/dashboards/{id}/shares/{share}")]
fn unshare_dashboard(id: i64, share: i64) -> Result<Json<Vec<ShareView>>> {
    shares::drop("dashboard", id, share).map(Json)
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

#[put("/filters/{id}/subscription")]
fn subscribe_to_filter(id: i64, input: Json<Subscribed>) -> Result<Json<FilterView>> {
    subscriptions::choose(id, &input).map(Json)
}

#[get("/filters/{id}/shares", read_only)]
fn filter_shares(id: i64) -> Result<Json<Vec<ShareView>>> {
    shares::list("filter", id).map(Json)
}

#[post("/filters/{id}/shares")]
fn share_filter(id: i64, input: Json<ShareInput>) -> Result<Json<Vec<ShareView>>> {
    shares::add("filter", id, input.0).map(Json)
}

#[delete("/filters/{id}/shares/{share}")]
fn unshare_filter(id: i64, share: i64) -> Result<Json<Vec<ShareView>>> {
    shares::drop("filter", id, share).map(Json)
}
