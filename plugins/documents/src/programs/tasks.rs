use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};
use acloud::serve::Served;

use super::asked::Asked;
use super::{answer, whole};
use crate::source::fresh;

const START: &str = "00000000-0000-4000-8000-";
const MOST: i64 = 100;

type Row = (i64, String, String, Option<String>, String, String);

pub fn name(mark: i64) -> String {
    format!("{START}{mark:012x}")
}

fn mark(name: &str) -> Option<i64> {
    i64::from_str_radix(name.trim().strip_prefix(START)?, 16).ok()
}

fn words(state: &str, reason: Option<&str>, mark: i64) -> (&'static str, Option<String>) {
    match (state, reason) {
        ("done", _) => (
            "SUCCESS",
            Some(format!("Success. New document id {mark} created")),
        ),
        ("failed", Some("locked")) => ("FAILURE", Some("The file asks for a password.".to_owned())),
        ("failed", Some("large")) => ("FAILURE", Some("The file is too large.".to_owned())),
        ("failed", _) => ("FAILURE", Some("The file is damaged.".to_owned())),
        ("reading", _) => ("STARTED", None),
        _ => ("PENDING", None),
    }
}

fn shown(row: Row, version: i64) -> Value {
    let (number, file, state, reason, came, altered) = row;
    let (status, result) = words(&state, reason.as_deref(), number);
    let is_over = result.is_some();
    let mut task = json!({
        "id": number,
        "task_id": name(number),
        "date_created": format!("{came}Z"),
        "date_done": is_over.then(|| format!("{altered}Z")),
        "acknowledged": false,
        "owner": super::ME,
    });
    if version == 9 {
        task["task_file_name"] = json!(file);
        task["task_name"] = json!("consume_file");
        task["type"] = json!("auto_task");
        task["status"] = json!(status);
        task["result"] = json!(result);
        task["related_document"] = json!(is_over.then(|| number.to_string()));
        return task;
    }
    task["task_type"] = json!("consume_file");
    task["trigger_source"] = json!("api_upload");
    task["status"] = json!(status.to_lowercase());
    task["input_data"] = json!({ "filename": file });
    task["related_document_ids"] = json!(is_over.then_some(number).as_slice());
    task["result_data"] = match (status, result) {
        ("SUCCESS", _) => json!({ "document_id": number }),
        (_, Some(why)) => json!({ "error_message": why }),
        _ => Value::Null,
    };
    task
}

pub fn tasks(person: &str, (rest, version): (&[&str], i64), request: &Served) -> Result<Response> {
    if rest == ["acknowledge"] && request.method == "POST" {
        return Ok(answer(200, &json!({ "result": 0 })));
    }
    if !rest.is_empty() {
        return Err(Error::not_found());
    }
    if request.method != "GET" {
        return Ok(Response::empty(405));
    }
    let asked = Asked::of(&request.query);
    let wanted = asked.get("task_id").map(|name| mark(name).unwrap_or(-1));
    let rows: Vec<Row> = statement(
        r#"SELECT d."mark", w."name", w."state", w."reason",
                  to_char(d."added" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS'),
                  to_char(greatest(d."added", w."changed") AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS')
           FROM "document" d JOIN "place" p ON p."id" = d."place" JOIN "paper" w ON w."id" = d."paper"
           WHERE d."person" = $1 AND p."person" = $1 AND (NOT p."mixed" OR p."checked" > $2)
             AND d."mark" IS NOT NULL
             AND CASE WHEN $3::bigint IS NULL THEN w."state" IN ('waiting', 'reading')
                      ELSE d."mark" = $3 END
           ORDER BY d."mark" DESC LIMIT $4"#,
    )
    .bind(person.to_owned())
    .bind(fresh())
    .bind(wanted)
    .bind(MOST)
    .rows()?;
    let rows: Vec<Value> = rows.into_iter().map(|row| shown(row, version)).collect();
    Ok(answer(
        200,
        &if version == 9 {
            Value::Array(rows)
        } else {
            whole(rows)
        },
    ))
}
