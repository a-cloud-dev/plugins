use std::collections::{BTreeMap, BTreeSet};

use acloud::prelude::*;
use acloud::serde_json::{self, Map, Value, json};

use super::backlog::Backlog;
use super::board::{Board, MOST_ON_PAGE};
use super::card::{Card, size_of};

const MOST_BYTES: usize = 850_000;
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

fn parents(board: &Board) -> Vec<Value> {
    let named: BTreeMap<i64, Value> = board
        .issues
        .iter()
        .filter_map(|issue| {
            let id = issue.parent_id?;
            let parent =
                json!({"id": id, "key": issue.parent_key, "summary": issue.parent_summary});
            issue.parent_key.as_ref().map(|_| (id, parent))
        })
        .collect();
    named.into_values().collect()
}

pub fn board(board: Board) -> Result<Value> {
    let parents = parents(&board);
    let found = board.issues.len();
    let (issues, rest) = board.apart();
    let mut value = serde_json::to_value(&rest)?;
    let Some(held) = value.as_object_mut() else {
        return Ok(value);
    };
    held.insert("parents".to_owned(), parents.into());
    let mut left = MOST_BYTES.saturating_sub(size_of(held)?);
    let mut kept = Vec::with_capacity(found);
    for issue in &issues {
        let card = Card::of(issue);
        let size = size_of(&card)? + 1;
        if size > left {
            break;
        }
        left -= size;
        kept.push(serde_json::to_value(card)?);
    }
    let is_cut = kept.len() < found || kept.len() >= MOST_ON_PAGE;
    held.insert("issues".to_owned(), kept.into());
    held.insert("cut".to_owned(), is_cut.into());
    Ok(value)
}
