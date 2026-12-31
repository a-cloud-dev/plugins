mod about;
mod asked;
mod change;
mod filter;
mod form;
mod found;
mod labels;
mod marks;
mod papers;
mod search;
mod story;
mod tasks;
mod trash;
mod upload;

use acloud::prelude::*;
use acloud::serde_json::{Value, json, to_vec};
use acloud::serve::Served;

use crate::history::{By, acting};
use crate::shelf::Group;

const HOME: &str = "/documents";
const ME: i64 = 1;

fn answer(status: u16, body: &Value) -> Response {
    let body = to_vec(body).unwrap_or_default();
    Response::new(status, "application/json", body)
}

fn no(field: &str, why: &str) -> Response {
    answer(400, &json!({ field: [why] }))
}

fn denied(why: &str) -> Response {
    answer(403, &json!({ "detail": why }))
}

fn whole(rows: Vec<Value>) -> Value {
    json!({ "count": rows.len(), "next": null, "previous": null, "results": rows })
}

fn address() -> Result<String> {
    Ok(format!("{}{HOME}/api", acloud::cloud_address()?))
}

pub fn served(request: &Served) -> Result<Response> {
    acting(By::Program, || answered(request))
}

fn answered(request: &Served) -> Result<Response> {
    let place = request.below(HOME).unwrap_or_default();
    let Some(("api", place)) = place.split_first().map(|(first, rest)| (*first, rest)) else {
        return Err(Error::not_found());
    };
    let Some(version) = asked::version(request.header("accept")) else {
        return Ok(answer(
            406,
            &json!({ "detail": "Versions 9 and 10 are answered." }),
        ));
    };
    let me = me()?;
    let is_german = me
        .language
        .as_deref()
        .is_some_and(|one| one.starts_with("de"));
    let person = me.id.as_str();
    marks::mark(person)?;
    let is_read = matches!(request.method.as_str(), "GET" | "HEAD");
    match place {
        ["documents", "post_document"] => upload::upload(person, is_german, request),
        ["documents", "bulk_edit"] => change::several(person, is_german, request),
        ["documents", rest @ ..] => papers::documents(person, (rest, is_german), request),
        ["correspondents", rest @ ..] => {
            labels::labels(person, (Group::Sender, is_german), rest, request)
        }
        ["document_types", rest @ ..] => {
            labels::labels(person, (Group::Kind, is_german), rest, request)
        }
        ["tags", rest @ ..] => labels::labels(person, (Group::Tag, is_german), rest, request),
        ["trash"] => trash::trash(person, is_german, request),
        ["tasks", rest @ ..] => tasks::tasks(person, (rest, version), request),
        _ if !is_read => Ok(Response::empty(405)),
        [] => about::places(),
        ["search", "autocomplete"] => search::words(person, &request.query),
        ["saved_views"] => about::views(person, is_german, version),
        _ => about::rest(&me, place),
    }
}
