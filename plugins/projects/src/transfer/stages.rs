use acloud::prelude::*;

use super::sheet::Sheet;
use crate::fail;
use crate::project::change::{self, ColumnInput, ConfigChange};
use crate::project::config;
use crate::tables::Status;

const MOST_COLUMNS: usize = 20;
const LONGEST_NAME: usize = 60;
const TODO: [&str; 14] = [
    "open", "opened", "reopened", "todo", "backlog", "new", "ideas", "inbox", "next", "later",
    "triage", "offen", "neu", "ideen",
];
const DONE: [&str; 13] = [
    "done",
    "closed",
    "complete",
    "completed",
    "finished",
    "resolved",
    "shipped",
    "canceled",
    "cancelled",
    "duplicate",
    "erledigt",
    "fertig",
    "abgeschlossen",
];
const SAME: [[&str; 2]; 4] = [
    ["todo", "offen"],
    ["inprogress", "inarbeit"],
    ["inreview", "prüfung"],
    ["done", "erledigt"],
];
const PLAIN: [&str; 3] = ["open", "opened", "closed"];

pub fn plain_name(name: &str) -> String {
    let letters = name.chars().filter(|c| c.is_alphanumeric());
    letters.flat_map(char::to_lowercase).collect()
}

pub fn is_same(one: &str, other: &str) -> bool {
    let (one, other) = (plain_name(one), plain_name(other));
    let pair = |[english, german]: &[&str; 2]| {
        (one == *english && other == *german) || (one == *german && other == *english)
    };
    one == other || SAME.iter().any(pair)
}

pub fn has_pair(name: &str) -> bool {
    let word = plain_name(name);
    SAME.iter().flatten().any(|held| *held == word)
}

pub fn is_plain(name: &str) -> bool {
    PLAIN.contains(&plain_name(name).as_str())
}

fn category_of(name: &str) -> &'static str {
    let word = plain_name(name);
    if DONE.contains(&word.as_str()) {
        return "done";
    }
    if TODO.contains(&word.as_str()) {
        return "todo";
    }
    "progress"
}

pub fn is_done(sheet: &Sheet, row: usize) -> bool {
    let is_filled = |name: &str| !sheet.read(row, name).is_empty();
    let is_named = category_of(sheet.read(row, "status")) == "done";
    is_named || is_filled("completed") || is_filled("resolved")
}

pub fn is_started(sheet: &Sheet, row: usize) -> bool {
    let name = sheet.read(row, "status");
    !name.is_empty() && category_of(name) == "progress"
}

pub fn alike<'a>(statuses: &'a [Status], name: &str, start: &'a Status) -> &'a Status {
    let of = |category: &str| statuses.iter().find(|held| held.category == category);
    let found = match category_of(name) {
        "done" => of("done"),
        _ => None,
    };
    found.unwrap_or(start)
}

#[acloud::data]
#[derive(Clone)]
pub struct StageChoice {
    pub name: String,
    pub status: i64,
}

pub fn chosen<'a>(
    statuses: &'a [Status],
    choices: &[StageChoice],
    name: &str,
) -> Option<&'a Status> {
    let choice = choices.iter().find(|choice| choice.name == name)?;
    statuses.iter().find(|held| held.id.get() == choice.status)
}

pub fn check(statuses: &[Status], choices: &[StageChoice]) -> Result<()> {
    let is_held = |choice: &StageChoice| chosen(statuses, choices, &choice.name).is_some();
    match choices.iter().all(is_held) {
        true => Ok(()),
        false => Err(fail::invalid(
            "This status is not in the project any more.",
            "Diesen Status gibt es im Projekt nicht mehr.",
        )),
    }
}

pub fn unknown(statuses: &[Status], sheet: &Sheet) -> Vec<StageChoice> {
    let is_todo = |held: &&Status| held.category == "todo";
    let Some(start) = statuses.iter().find(is_todo).or(statuses.first()) else {
        return Vec::new();
    };
    let names = missing(statuses, sheet, &[]).into_iter();
    let choice = |name: String| StageChoice {
        status: alike(statuses, &name, start).id.get(),
        name,
    };
    names.map(choice).collect()
}

fn missing(statuses: &[Status], sheet: &Sheet, chosen: &[StageChoice]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for row in 0..sheet.rows.len() {
        let name = sheet.read(row, "status");
        let fits = !plain_name(name).is_empty() && name.chars().count() <= LONGEST_NAME;
        let held = statuses.iter().map(|status| &status.name).chain(&names);
        let is_known = held.into_iter().any(|held| is_same(held, name));
        let is_chosen = chosen.iter().any(|choice| choice.name == name);
        if fits && !is_plain(name) && !is_known && !is_chosen {
            names.push(name.to_owned());
        }
    }
    names
}

fn placed(columns: &mut Vec<ColumnInput>, statuses: &[Status]) {
    let is_done = |id: &i64| {
        let held = statuses.iter().find(|status| status.id.get() == *id);
        held.is_some_and(|status| status.category == "done")
    };
    let end = columns
        .iter()
        .position(|column| column.status_ids.iter().any(is_done))
        .unwrap_or(columns.len());
    let held: Vec<i64> = columns
        .iter()
        .flat_map(|column| column.status_ids.clone())
        .collect();
    let (done, open): (Vec<_>, Vec<_>) = statuses
        .iter()
        .filter(|status| !held.contains(&status.id.get()))
        .partition(|status| status.category == "done");
    let column = |status: &Status| ColumnInput {
        name: status.name.clone(),
        wip_limit: None,
        status_ids: vec![status.id.get()],
    };
    columns.splice(end..end, open.into_iter().map(column));
    columns.extend(done.into_iter().map(column));
}

pub fn add(project: i64, sheet: &Sheet, chosen: &[StageChoice]) -> Result<()> {
    let statuses = config::statuses(project)?;
    let names = missing(&statuses, sheet, chosen);
    if names.is_empty() {
        return Ok(());
    }
    let mut columns: Vec<ColumnInput> = config::columns(project)?
        .into_iter()
        .map(Into::into)
        .collect();
    let unplaced = statuses.iter().filter(|status| {
        !columns
            .iter()
            .any(|column| column.status_ids.contains(&status.id.get()))
    });
    let room = MOST_COLUMNS.saturating_sub(columns.len() + unplaced.count());
    for name in names.into_iter().take(room) {
        let category = category_of(&name).to_owned();
        let at = None;
        change::apply(project, ConfigChange::AddStatus { name, category, at })?;
    }
    placed(&mut columns, &config::statuses(project)?);
    let board = None;
    change::apply(project, ConfigChange::SetColumns { columns, board })
}
