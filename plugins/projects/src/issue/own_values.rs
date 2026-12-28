use std::collections::BTreeMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::history::Changes;
use crate::names::Names;
use crate::tables::{CustomField, Issue, IssueValue, NewIssueValue};
use crate::{dates, fail};

const LINE: usize = 2000;
const PARAGRAPH: usize = 10_000;
const SEVERAL: usize = 50;
const TOLD_LETTERS: usize = 200;

fn is_text(value: &Value, most: usize) -> bool {
    value
        .as_str()
        .is_some_and(|text| text.chars().count() <= most)
}

fn is_option(field: &CustomField, value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| field.options.0.iter().any(|option| option == text))
}

fn are(value: &Value, fit: impl Fn(&Value) -> bool) -> bool {
    value
        .as_array()
        .is_some_and(|all| all.len() <= SEVERAL && all.iter().all(fit))
}

fn is_address(value: &Value) -> bool {
    let known = |text: &str| {
        let rest = text
            .strip_prefix("https://")
            .or_else(|| text.strip_prefix("http://"));
        rest.is_some_and(|rest| !rest.is_empty() && !text.contains(char::is_whitespace))
    };
    is_text(value, LINE) && value.as_str().is_some_and(known)
}

fn is_moment(value: &Value) -> bool {
    value.as_str().is_some_and(|text| {
        let at = dates::parse_moment(text);
        at.is_some_and(|at| dates::moment_text(at) == text)
    })
}

pub fn fits(field: &CustomField, value: &Value) -> Result<()> {
    let fits = match field.kind.as_str() {
        "number" => value.is_number(),
        "date" => value
            .as_str()
            .is_some_and(|day| dates::parse_date(day).is_some()),
        "moment" => is_moment(value),
        "select" | "cascade" => is_option(field, value),
        "multiselect" => are(value, |one| is_option(field, one)),
        "people" => are(value, |one| is_text(one, LINE)),
        "url" => is_address(value),
        "paragraph" => is_text(value, PARAGRAPH),
        _ => is_text(value, LINE),
    };
    if fits {
        return Ok(());
    }
    Err(fail::invalid(
        &format!("The value does not fit the field {}.", field.name),
        &format!("Der Wert passt nicht zum Feld {}.", field.name),
    ))
}

fn told(kind: &str, value: &Value) -> Result<String> {
    let one = |value: &Value| match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    };
    let mut parts: Vec<String> = match value {
        Value::Array(all) => all.iter().map(one).collect(),
        value => vec![one(value)],
    };
    if kind == "user" || kind == "people" {
        let names = Names::load(parts.clone())?;
        parts = parts.iter().filter_map(|id| names.get(id)).collect();
    }
    Ok(parts.join(", ").chars().take(TOLD_LETTERS).collect())
}

type Values = BTreeMap<String, Option<Value>>;

pub fn hold(issue: i64, values: &Values) -> Result<bool> {
    let held = IssueValue::query()
        .filter(IssueValue::ISSUE_ID.eq(issue))
        .all()?;
    Ok(values.iter().all(|(field, value)| {
        let own = held.iter().find(|one| one.field_id.to_string() == *field);
        own.map(|own| &own.value.0) == value.as_ref().filter(|value| !value.is_null())
    }))
}

pub fn set(issue: &Issue, values: &Values, changes: &mut Changes) -> Result<()> {
    for (field, value) in values {
        let id: i64 = field.parse().unwrap_or(0);
        let found = CustomField::find(Id::from(id))?
            .filter(|f| f.project_id == issue.project_id)
            .ok_or_else(|| fail::invalid("Unknown field.", "Unbekanntes Feld."))?;
        let held = IssueValue::query()
            .filter(IssueValue::ISSUE_ID.eq(issue.id.get()))
            .filter(IssueValue::FIELD_ID.eq(id))
            .first()?;
        let new = value.as_ref().filter(|value| !value.is_null());
        if held.as_ref().map(|held| &held.value.0) == new {
            continue;
        }
        let old = held.as_ref().map(|held| told(&found.kind, &held.value.0));
        if let Some(held) = held {
            IssueValue::delete(held.id)?;
        }
        if let Some(value) = new {
            fits(&found, value)?;
            IssueValue::insert(NewIssueValue {
                issue_id: issue.id.get(),
                field_id: id,
                value: Json(value.clone()),
            })?;
        }
        let new = new.map(|value| told(&found.kind, value)).transpose()?;
        changes.own(&found.name, old.transpose()?, new);
    }
    Ok(())
}
