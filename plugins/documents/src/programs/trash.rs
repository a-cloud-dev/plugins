use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};
use acloud::serve::Served;

use super::asked::{Asked, body};
use super::filter::Filter;
use super::found::{Wish, found, still_there};
use super::labels::Labels;
use super::papers::shown;
use super::{answer, denied, no, whole};
use crate::shelf::set_away;

const MOST: i64 = 100;
const AT_ONCE: usize = 200;

fn restore(person: &str, marks: Vec<i64>) -> Result<Response> {
    if marks.is_empty() || marks.len() > AT_ONCE {
        return Ok(no("documents", "Send 1 to 200 documents at once."));
    }
    let ids: Vec<(i64,)> = statement(
        r#"SELECT "id" FROM "document" WHERE "person" = $1 AND "away" IS NOT NULL
             AND "mark" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
    )
    .bind(person.to_owned())
    .bind(Json(marks))
    .rows()?;
    set_away(&ids.into_iter().map(|(id,)| id).collect::<Vec<_>>(), false)?;
    Ok(answer(200, &json!({ "result": "OK" })))
}

pub fn trash(person: &str, is_german: bool, request: &Served) -> Result<Response> {
    if request.method == "POST" {
        let sent = body(request)?;
        let marks = sent.get("documents").and_then(Value::as_array);
        let marks = marks.into_iter().flatten().filter_map(Value::as_i64);
        return match sent.get("action").and_then(Value::as_str) {
            Some("restore") => restore(person, marks.collect()),
            Some("empty") => Ok(denied("Files are deleted in Files.")),
            _ => Ok(no("action", "Use restore.")),
        };
    }
    if request.method != "GET" {
        return Ok(Response::empty(405));
    }
    let labels = Labels::of(person, is_german)?;
    let asked = Asked::of(&request.query);
    let page = asked.number("page").unwrap_or(1).clamp(1, 100_000);
    let wish = Wish {
        order: "",
        many: MOST,
        from: (page - 1) * MOST,
        is_away: true,
    };
    let (rows, _) = found(person, &Filter::of(person, &Asked::of(""), &labels)?, wish)?;
    let rows = still_there(rows)?;
    let rows = rows.iter().map(|one| shown(one, &labels, "", Vec::new()));
    Ok(answer(200, &whole(rows.collect())))
}
