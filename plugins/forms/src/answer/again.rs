use std::collections::BTreeMap;

use super::{Value, Values};
use crate::paper::{Item, Kind, Paper};

type Lines = BTreeMap<String, Vec<String>>;

fn gone_of(item: &Item, picks: &[String]) -> Vec<String> {
    let is_gone = |id: &&String| item.option_text(id).is_none();
    picks.iter().filter(is_gone).cloned().collect()
}

pub fn offered(paper: &Paper, before: &Values) -> Values {
    let part = |(id, value): (&String, &Value)| {
        let item = paper.find(id)?;
        let is_there = |id: &String| item.option_text(id).is_some();
        let mut value = value.clone();
        value.picks.retain(is_there);
        value
            .lines
            .retain(|row, _| item.rows.iter().any(|one| one.id == *row));
        for picks in value.lines.values_mut() {
            picks.retain(is_there);
        }
        Some((id.clone(), value))
    };
    before.iter().filter_map(part).collect()
}

fn lines_of(item: &Item, before: &Lines, lines: &mut Lines) {
    for (row, picks) in before {
        if item.rows.iter().all(|one| one.id != *row) {
            lines.insert(row.clone(), picks.clone());
            continue;
        }
        let new = lines.entry(row.clone()).or_default();
        if new.is_empty() || item.many {
            new.extend(gone_of(item, picks));
        }
    }
    lines.retain(|_, picks| !picks.is_empty());
}

pub fn with_gone(paper: &Paper, before: &Values, mut new: Values, asked: &[&str]) -> Values {
    for (id, old) in before {
        let Some(item) = paper.find(id) else {
            new.insert(id.clone(), old.clone());
            continue;
        };
        if !asked.contains(&id.as_str()) {
            continue;
        }
        let mut value = new.remove(id).unwrap_or_default();
        if value.is_empty() || item.kind == Kind::Many {
            value.picks.extend(gone_of(item, &old.picks));
        }
        lines_of(item, &old.lines, &mut value.lines);
        if !value.is_empty() {
            new.insert(id.clone(), value);
        }
    }
    new
}
