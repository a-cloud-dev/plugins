use std::collections::HashMap;

use acloud::prelude::*;

use super::sheet::Sheet;
use crate::fail;

const FIELDS: [&str; 16] = [
    "summary",
    "description",
    "type",
    "status",
    "priority",
    "assignee",
    "labels",
    "points",
    "start",
    "due",
    "parent",
    "parent name",
    "id",
    "key",
    "completed",
    "comment",
];
const SHOWN: usize = 80;

const OTHER_NAMES: [(&str, &str); 51] = [
    ("issue type", "type"),
    ("issue key", "key"),
    ("issue id", "id"),
    ("task id", "id"),
    ("card id", "id"),
    ("due date", "due"),
    ("story points", "points"),
    ("story point estimate", "points"),
    ("custom field (story points)", "points"),
    ("custom field (story point estimate)", "points"),
    ("parent id", "parent"),
    ("parent key", "parent"),
    ("epic link", "parent"),
    ("custom field (epic link)", "parent"),
    ("custom field (parent link)", "parent"),
    ("label", "labels"),
    ("start date", "start"),
    ("custom field (start date)", "start"),
    ("state", "status"),
    ("section/column", "status"),
    ("list name", "status"),
    ("notes", "description"),
    ("card description", "description"),
    ("tags", "labels"),
    ("estimate", "points"),
    ("weight", "points"),
    ("assignee username", "assignee"),
    ("parent issue", "parent"),
    ("parent task", "parent name"),
    ("completed at", "completed"),
    ("comments", "comment"),
    ("zusammenfassung", "summary"),
    ("beschreibung", "description"),
    ("typ", "type"),
    ("vorgangstyp", "type"),
    ("vorgangsschlüssel", "key"),
    ("vorgangs-id", "id"),
    ("schlüssel", "key"),
    ("priorität", "priority"),
    ("zugewiesen", "assignee"),
    ("zugewiesene person", "assignee"),
    ("bearbeiter", "assignee"),
    ("stichwörter", "labels"),
    ("schlagwörter", "labels"),
    ("punkte", "points"),
    ("startdatum", "start"),
    ("beginn", "start"),
    ("fällig", "due"),
    ("fälligkeitsdatum", "due"),
    ("übergeordnet", "parent"),
    ("kommentar", "comment"),
];
const OTHER_SUMMARIES: [&str; 6] = [
    "title",
    "card name",
    "name",
    "titel",
    "aufgabe",
    "task name",
];

#[acloud::data]
pub struct ColumnChoice {
    pub title: String,
    pub field: String,
}

#[acloud::data]
pub struct ImportColumn {
    pub title: String,
    pub field: String,
    pub example: String,
}

#[acloud::data]
pub struct ImportColumns {
    pub columns: Vec<ImportColumn>,
    pub rows: usize,
}

fn field_of(title: &str) -> Option<&'static str> {
    let title = title.trim().to_lowercase();
    let own = FIELDS.iter().find(|field| **field == title);
    let other = || OTHER_NAMES.iter().find(|(other, _)| *other == title);
    own.copied().or_else(|| other().map(|(_, field)| *field))
}

pub struct Columns {
    pub places: HashMap<&'static str, Vec<usize>>,
    pub is_foreign: bool,
}

fn chosen(field: &str) -> Result<Option<&'static str>> {
    if field.is_empty() {
        return Ok(None);
    }
    let found = FIELDS.iter().find(|own| **own == field).copied();
    let unknown = || fail::invalid("Unknown field.", "Unbekanntes Feld.");
    found.map(Some).ok_or_else(unknown)
}

pub fn read(titles: &[String], choices: &[ColumnChoice]) -> Result<Columns> {
    let mut fields = Vec::new();
    for title in titles {
        let choice = choices.iter().find(|choice| choice.title == title.trim());
        fields.push(match choice {
            Some(choice) => chosen(&choice.field)?,
            None => field_of(title),
        });
    }
    let is_chosen = |title: &str| choices.iter().any(|choice| choice.title == title.trim());
    if !fields.contains(&Some("summary")) {
        let at = OTHER_SUMMARIES.iter().find_map(|name| {
            titles
                .iter()
                .position(|title| title.trim().to_lowercase() == *name && !is_chosen(title))
        });
        if let Some(at) = at {
            fields[at] = Some("summary");
        }
    }
    let is_summary = |title: &String| title.trim().eq_ignore_ascii_case("summary");
    let mut places: HashMap<&'static str, Vec<usize>> = HashMap::new();
    for (at, field) in fields.into_iter().enumerate() {
        if let Some(field) = field {
            places.entry(field).or_default().push(at);
        }
    }
    Ok(Columns {
        places,
        is_foreign: !titles.iter().any(is_summary),
    })
}

pub fn shown(sheet: &Sheet) -> ImportColumns {
    let mut columns: Vec<ImportColumn> = Vec::new();
    for (at, title) in sheet.titles.iter().enumerate() {
        let title = title.trim();
        let example = sheet.example(at);
        if example.is_empty() || columns.iter().any(|column| column.title == title) {
            continue;
        }
        columns.push(ImportColumn {
            title: title.to_owned(),
            field: sheet.field_at(at).unwrap_or_default().to_owned(),
            example,
        });
    }
    columns.sort_by_key(|column| column.field.is_empty());
    columns.truncate(SHOWN);
    ImportColumns {
        columns,
        rows: sheet.rows.len(),
    }
}
