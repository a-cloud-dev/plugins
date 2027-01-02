use std::collections::BTreeMap;

use acloud::prelude::*;
use acloud::serde_json::{Map, Value, json, to_value};
use acloud::serve::Served;

use super::asked::{Asked, body};
use super::{ME, answer, no};
use crate::history::{Happened, moments};
use crate::notes::{self, Remark};

fn one(note: &Remark) -> Value {
    json!({
        "id": note.id,
        "note": note.text,
        "created": note.made.to_string(),
        "user": { "id": ME, "username": "", "first_name": "", "last_name": "" },
    })
}

pub fn noted(ids: &[i64]) -> Result<BTreeMap<i64, Vec<Value>>> {
    let mut noted: BTreeMap<i64, Vec<Value>> = BTreeMap::new();
    for (document, note) in notes::notes(ids)? {
        noted.entry(document).or_default().push(one(&note));
    }
    Ok(noted)
}

pub fn listed(ids: &[i64], most: usize) -> Result<BTreeMap<i64, Vec<Value>>> {
    let mut room: BTreeMap<i64, usize> = BTreeMap::new();
    let mut listed: BTreeMap<i64, Vec<Value>> = BTreeMap::new();
    for (document, mut note) in notes::notes(ids)? {
        let left = room.entry(document).or_insert(most);
        note.text.truncate(note.text.floor_char_boundary(*left));
        *left -= note.text.len();
        if !note.text.is_empty() {
            listed.entry(document).or_default().push(one(&note));
        }
    }
    Ok(listed)
}

pub fn notes(document: i64, request: &Served) -> Result<Response> {
    match request.method.as_str() {
        "GET" | "HEAD" => {}
        "POST" => {
            let sent = body(request)?;
            let text = sent.get("note").and_then(Value::as_str).unwrap_or_default();
            if text.trim().is_empty() {
                return Ok(no("note", "This field may not be blank."));
            }
            notes::put(&[document], text, None)?;
        }
        "DELETE" => {
            let id = Asked::of(&request.query).number("id").unwrap_or_default();
            let held = notes::notes(&[document])?;
            if !held.iter().any(|(_, note)| note.id == id) {
                return Err(Error::not_found());
            }
            notes::change(id, "")?;
        }
        _ => return Ok(Response::empty(405)),
    }
    let mut noted = noted(&[document])?.remove(&document).unwrap_or_default();
    noted.reverse();
    Ok(answer(200, &Value::Array(noted)))
}

fn event((at, moment): (usize, &Happened)) -> Value {
    let changes = moment.steps.iter().map(|step| {
        let what = to_value(step.what).unwrap_or_default();
        let name = what.as_str().unwrap_or_default().to_owned();
        let name = step.name.clone().unwrap_or(name);
        (name, json!([step.was.join(", "), step.now.join(", ")]))
    });
    json!({
        "id": at + 1,
        "timestamp": moment.made.to_string(),
        "action": "update",
        "changes": Value::Object(changes.collect::<Map<_, _>>()),
        "actor": { "id": ME, "username": "" },
    })
}

pub fn history(document: i64) -> Result<Response> {
    let events = moments(document)?;
    let events: Vec<Value> = events.iter().enumerate().map(event).collect();
    Ok(answer(200, &Value::Array(events)))
}
