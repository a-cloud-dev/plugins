use std::collections::HashMap;

use super::draft;
use super::sheet::{self, Sheet};
use super::stages;
use crate::dates;
use crate::planning::sprints::Past;

const LONGEST_NAME: usize = 80;

pub fn names(sheet: &Sheet, row: usize) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for cell in sheet.all(row, "sprint") {
        let name: String = cell.chars().take(LONGEST_NAME).collect();
        found.retain(|held| *held != name);
        found.push(name);
    }
    found
}

#[derive(Default)]
struct Seen {
    was_left: bool,
    has_open: bool,
    started: usize,
    last: Option<i64>,
    committed: f64,
    completed: f64,
}

fn seen(sheet: &Sheet) -> Vec<(String, Seen)> {
    let mut at: HashMap<String, usize> = HashMap::new();
    let mut found: Vec<(String, Seen)> = Vec::new();
    for row in 0..sheet.rows.len() {
        let points = draft::points(sheet, row).ok().flatten().unwrap_or(0.0);
        let is_done = stages::is_done(sheet, row);
        let resolved = sheet::moment(sheet.read(row, "resolved"));
        let names = names(sheet, row);
        for (place, name) in names.iter().enumerate() {
            let place_of = *at.entry(name.to_lowercase()).or_insert_with(|| {
                found.push((name.clone(), Seen::default()));
                found.len() - 1
            });
            let held = &mut found[place_of].1;
            held.committed += points;
            if place + 1 < names.len() {
                held.was_left = true;
            } else if is_done {
                held.completed += points;
                held.last = held.last.max(resolved);
            } else {
                held.has_open = true;
                held.started += usize::from(stages::is_started(sheet, row));
            }
        }
    }
    found
}

pub fn of(sheet: &Sheet) -> Vec<Past> {
    let seen = seen(sheet);
    let most = seen.iter().map(|(_, seen)| seen.started).max();
    let mut found: Vec<Past> = seen
        .into_iter()
        .map(|(name, seen)| {
            let is_running = seen.started > 0 && Some(seen.started) == most;
            let is_over = !seen.has_open || (seen.was_left && !is_running);
            Past {
                name,
                closed_at: is_over.then(|| seen.last.unwrap_or_else(dates::now)),
                committed: seen.committed,
                completed: seen.completed,
            }
        })
        .collect();
    found.sort_by_key(|past| past.closed_at.unwrap_or(i64::MAX));
    found
}
