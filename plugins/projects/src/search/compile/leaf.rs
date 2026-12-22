use acloud::serde_json::{Value as Json, json};

use super::super::QueryError;
use super::super::ast::{Field, Func, Op, Value};
use super::super::values::{category_of, moment, number_of, people_of, priority_of, text_of};
use crate::dates::{self, DAY};

const OPEN: f64 = 1e300;
const CONTAINS_CHARS: usize = 200;

fn words(values: &[Value]) -> Result<Vec<String>, QueryError> {
    values
        .iter()
        .map(|v| text_of(v).map(str::to_lowercase))
        .collect()
}

fn listed(field: &str, values: Vec<String>) -> Json {
    json!({"f": field, "v": values})
}

fn named(field: Field) -> Option<&'static str> {
    Some(match field {
        Field::Project => "project",
        Field::Key => "key",
        Field::Type => "type",
        Field::Status => "status",
        Field::Component => "component",
        Field::FixVersion => "fixversion",
        Field::Parent => "parent",
        Field::Labels => "label",
        _ => return None,
    })
}

fn people(field: &str, values: &[Value]) -> Result<Json, QueryError> {
    let mut ids = Vec::new();
    for value in values {
        ids.extend(people_of(value)?);
    }
    Ok(listed(field, ids))
}

fn special(
    field: &str,
    values: &[Value],
    is_special: impl Fn(&Value) -> bool,
) -> Result<Json, QueryError> {
    let rest: Vec<Value> = values.iter().filter(|v| !is_special(v)).cloned().collect();
    let mut leaf = listed(field, words(&rest)?);
    leaf["u"] = json!(rest.len() != values.len());
    Ok(leaf)
}

fn range(field: &str, ranges: Vec<Json>) -> Json {
    json!({"f": field, "r": ranges})
}

fn span(low: impl Into<Json>, high: impl Into<Json>, open_low: bool, open_high: bool) -> Json {
    json!([low.into(), high.into(), open_low, open_high])
}

fn day_range(value: &Value, now: i64) -> Result<Json, QueryError> {
    let start = moment(value, now)?.div_euclid(DAY) * DAY;
    Ok(span(start, start + DAY, false, true))
}

fn date_name(field: Field) -> &'static str {
    match field {
        Field::Created => "created",
        Field::Updated => "updated",
        Field::Resolved => "resolved",
        Field::Due => "due",
        _ => "start",
    }
}

fn numbers(field: Field, values: &[Value], now: i64) -> Result<Json, QueryError> {
    let ranges: Result<Vec<Json>, QueryError> = values
        .iter()
        .map(|value| match field {
            Field::Priority => {
                let p = priority_of(text_of(value)?)?;
                Ok(span(p, p, false, false))
            }
            Field::Points => {
                let p = number_of(value)?;
                Ok(span(p, p, false, false))
            }
            Field::Due | Field::Start => {
                let day = dates::date_text(moment(value, now)?);
                Ok(span(day.clone(), day, false, false))
            }
            _ => day_range(value, now),
        })
        .collect();
    let name = match field {
        Field::Priority => "priority",
        Field::Points => "points",
        other => date_name(other),
    };
    Ok(range(name, ranges?))
}

pub fn equal(field: Field, values: &[Value], now: i64) -> Result<Json, QueryError> {
    if let Some(name) = named(field) {
        return Ok(listed(name, words(values)?));
    }
    match field {
        Field::Assignee => people("assignee", values),
        Field::Reporter => people("reporter", values),
        Field::Watcher => people("watcher", values),
        Field::StatusCategory => {
            let found: Result<Vec<String>, QueryError> = values
                .iter()
                .map(|v| Ok(category_of(text_of(v)?)?.to_owned()))
                .collect();
            Ok(listed("category", found?))
        }
        Field::Sprint => special("sprint", values, |v| {
            matches!(v, Value::Func(Func::OpenSprints))
        }),
        Field::Resolution => special(
            "resolution",
            values,
            |v| matches!(v, Value::Text(t) if t.eq_ignore_ascii_case("unresolved")),
        ),
        Field::Text | Field::Summary | Field::Description => contains(field, values),
        Field::Priority
        | Field::Points
        | Field::Created
        | Field::Updated
        | Field::Resolved
        | Field::Due
        | Field::Start => numbers(field, values, now),
        _ => Err(QueryError::new(
            "this field cannot be compared with =",
            "Dieses Feld kann nicht mit = verglichen werden",
            0,
        )),
    }
}

pub fn contains(field: Field, values: &[Value]) -> Result<Json, QueryError> {
    let name = match field {
        Field::Summary => "has_summary",
        Field::Description => "has_description",
        Field::Text => "has_text",
        _ => {
            return Err(QueryError::new(
                "only text, summary and description support ~",
                "Nur text, summary und description unterstützen ~",
                0,
            ));
        }
    };
    let found: Result<Vec<String>, QueryError> = values
        .iter()
        .map(|v| {
            let text: String = text_of(v)?.chars().take(CONTAINS_CHARS).collect();
            Ok(text.to_lowercase())
        })
        .collect();
    Ok(listed(name, found?))
}

fn bounds(op: Op, at: Json, low: Json, high: Json) -> Json {
    match op {
        Op::Gt => span(at, high, true, false),
        Op::Ge => span(at, high, false, false),
        Op::Lt => span(low, at, false, true),
        _ => span(low, at, false, false),
    }
}

fn number_bounds(op: Op, at: impl Into<Json>) -> Json {
    bounds(op, at.into(), json!(-OPEN), json!(OPEN))
}

pub fn ordered(field: Field, op: Op, value: &Value, now: i64) -> Result<Json, QueryError> {
    let (name, found) = match field {
        Field::Created | Field::Updated | Field::Resolved => {
            let mut at = moment(value, now)?;
            let is_day =
                matches!(value, Value::Text(t) if t.len() == 10 && !t.starts_with(['-', '+']));
            if matches!(op, Op::Gt | Op::Le) && is_day {
                at += DAY - 1;
            }
            (date_name(field), number_bounds(op, at))
        }
        Field::Due | Field::Start => {
            let at = dates::date_text(moment(value, now)?);
            (
                date_name(field),
                bounds(op, json!(at), json!(""), json!("~")),
            )
        }
        Field::Priority => ("priority", number_bounds(op, priority_of(text_of(value)?)?)),
        Field::Points => ("points", number_bounds(op, number_of(value)?)),
        _ => {
            return Err(QueryError::new(
                "this field cannot be compared with < or >",
                "Dieses Feld kann nicht mit < oder > verglichen werden",
                0,
            ));
        }
    };
    Ok(range(name, vec![found]))
}

pub fn empty(field: Field) -> Result<Json, QueryError> {
    let name = match field {
        Field::Assignee => "no_assignee",
        Field::Reporter => "no_reporter",
        Field::Labels => "no_labels",
        Field::Component => "no_component",
        Field::FixVersion => "no_fixversion",
        Field::Sprint => "no_sprint",
        Field::Due => "no_due",
        Field::Start => "no_start",
        Field::Resolved => "no_resolved",
        Field::Resolution => "no_resolution",
        Field::Parent => "no_parent",
        Field::Points => "no_points",
        Field::Description => "no_description",
        Field::Watcher => "no_watcher",
        _ => {
            return Err(QueryError::new(
                "this field is never empty",
                "Dieses Feld ist nie leer",
                0,
            ));
        }
    };
    Ok(json!({"f": name}))
}
