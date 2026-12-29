use std::collections::HashMap;

use acloud::prelude::*;

use super::import::ImportNote;
use super::levels::TypeChoice;
use super::sheet::Sheet;
use super::stages::StageChoice;
use crate::fail;

const FIELDS: [&str; 31] = [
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
    "reporter",
    "created",
    "updated",
    "resolved",
    "sprint",
    "components",
    "versions",
    "affected",
    "resolution",
    "original",
    "remaining",
    "work",
    "link",
    "attachment",
    "own",
];
const SHOWN: usize = 80;

const OTHER_NAMES: [(&str, &str); 83] = [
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
    ("created at", "created"),
    ("updated at", "updated"),
    ("resolved at", "resolved"),
    ("fix versions", "versions"),
    ("fix version/s", "versions"),
    ("affects versions", "affected"),
    ("affects version/s", "affected"),
    ("affected versions", "affected"),
    ("betroffene versionen", "affected"),
    ("lösung", "resolution"),
    ("component/s", "components"),
    ("component", "components"),
    ("custom field (sprint)", "sprint"),
    ("original estimate", "original"),
    ("remaining estimate", "remaining"),
    ("log work", "work"),
    ("autor", "reporter"),
    ("erstellt", "created"),
    ("aktualisiert", "updated"),
    ("erledigt", "resolved"),
    ("komponente", "components"),
    ("komponenten", "components"),
    ("lösungsversion", "versions"),
    ("lösungsversionen", "versions"),
    ("ursprüngliche schätzung", "original"),
    ("verbleibende schätzung", "remaining"),
    ("arbeit protokollieren", "work"),
    ("kommentare", "comment"),
    ("attachments", "attachment"),
    ("anhang", "attachment"),
    ("anhänge", "attachment"),
    ("anlage", "attachment"),
];
const OUR_HEAD: [&str; 3] = ["Key", "Type", "Title"];

const OTHER_SUMMARIES: [&str; 6] = [
    "title",
    "card name",
    "name",
    "titel",
    "aufgabe",
    "task name",
];

#[acloud::data]
#[derive(Clone)]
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
#[serde(rename_all = "camelCase")]
pub struct ImportColumns {
    pub columns: Vec<ImportColumn>,
    pub rows: usize,
    pub strangers: Vec<String>,
    pub notes: Vec<ImportNote>,
    pub types: Vec<TypeChoice>,
    pub statuses: Vec<StageChoice>,
    pub known: usize,
    pub failed: Vec<ImportNote>,
    pub open_date: Option<String>,
}

pub fn bare(title: &str) -> &str {
    let title = title.trim();
    let is_wrapped = title.to_lowercase().starts_with("custom field (");
    let inner = title.split_once('(').map(|(_, inner)| inner);
    let inner = inner.and_then(|inner| inner.strip_suffix(')'));
    inner.filter(|_| is_wrapped).unwrap_or(title)
}

pub fn direction(title: &str) -> Option<(bool, String)> {
    let title = title.trim().to_lowercase();
    let (is_inward, rest) = match title.strip_prefix("inward issue link (") {
        Some(rest) => (true, rest),
        None => (false, title.strip_prefix("outward issue link (")?),
    };
    Some((is_inward, rest.trim_end_matches(')').to_owned()))
}

fn field_of(title: &str, fields: &[String]) -> Option<&'static str> {
    if direction(title).is_some() {
        return Some("link");
    }
    let is_own = |title: &str| fields.iter().any(|own| own.eq_ignore_ascii_case(title));
    let name = bare(title);
    let title = title.trim().to_lowercase();
    let own = FIELDS.iter().find(|field| **field == title);
    let other = || OTHER_NAMES.iter().find(|(other, _)| *other == title);
    own.copied()
        .or_else(|| other().map(|(_, field)| *field))
        .or_else(|| is_own(name).then_some("own"))
}

#[derive(Default)]
pub struct Wishes<'a> {
    pub choices: &'a [ColumnChoice],
    pub fields: Vec<String>,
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

pub fn read(titles: &[String], wishes: &Wishes<'_>) -> Result<Columns> {
    let choices = wishes.choices;
    let mut fields = Vec::new();
    for title in titles {
        let choice = choices.iter().find(|choice| choice.title == title.trim());
        fields.push(match choice {
            Some(choice) => chosen(&choice.field)?,
            None => field_of(title, &wishes.fields),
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
    let is_ours = titles.iter().map(|title| title.trim()).take(3).eq(OUR_HEAD);
    let mut places: HashMap<&'static str, Vec<usize>> = HashMap::new();
    for (at, field) in fields.into_iter().enumerate() {
        if let Some(field) = field {
            places.entry(field).or_default().push(at);
        }
    }
    Ok(Columns {
        places,
        is_foreign: !is_ours && !titles.iter().any(is_summary),
    })
}

pub fn shown(sheet: &Sheet) -> ImportColumns {
    let mut columns: Vec<ImportColumn> = Vec::new();
    let examples = sheet.examples().into_iter();
    for (at, (title, example)) in sheet.titles.iter().zip(examples).enumerate() {
        let title = title.trim();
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
        strangers: Vec::new(),
        notes: Vec::new(),
        types: Vec::new(),
        statuses: Vec::new(),
        known: 0,
        failed: Vec::new(),
        open_date: sheet.days.open.clone(),
    }
}
