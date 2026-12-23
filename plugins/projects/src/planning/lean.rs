use std::collections::BTreeSet;

use acloud::prelude::*;
use acloud::serde_json::{self, Map, Value};

use super::backlog::Backlog;

const UNUSED: [&str; 6] = [
    "number",
    "projectKey",
    "rank",
    "reporterId",
    "createdAt",
    "updatedAt",
];

fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null | Value::Bool(false) => true,
        Value::Array(held) => held.is_empty(),
        _ => false,
    }
}

fn slim(row: &mut Map<String, Value>, epics: &BTreeSet<i64>) {
    let is_known = row
        .get("parentId")
        .and_then(Value::as_i64)
        .is_some_and(|id| epics.contains(&id));
    row.retain(|name, value| {
        let is_told = is_known && matches!(name.as_str(), "parentKey" | "parentSummary");
        !is_told && !is_empty(value) && !UNUSED.contains(&name.as_str())
    });
}

pub fn backlog(backlog: &Backlog) -> Result<Value> {
    let epics = backlog.epics.iter().map(|epic| epic.id).collect();
    let mut value = serde_json::to_value(backlog)?;
    if let Some(rows) = value.get_mut("issues").and_then(Value::as_array_mut) {
        for row in rows.iter_mut().filter_map(Value::as_object_mut) {
            slim(row, &epics);
        }
    }
    Ok(value)
}
