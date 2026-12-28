use std::collections::HashMap;

use acloud::Error;
use acloud::blobs::Blob;
use acloud::prelude::*;

use super::belongings::Belongings;
pub use super::columns::ImportColumns;
use super::columns::{self, ColumnChoice, Wishes};
use super::days::Order;
use super::kinds::Kinds;
use super::levels::TypeChoice;
use super::numbers::{self, Numbers};
use super::people::{People, PersonChoice};
use super::reading::Reading;
use super::sheet::{self, Sheet};
use super::{losses, missing, stages, store, ties};
use crate::access::{self, Level};
use crate::fail;
use crate::project::config;
use crate::tables::CustomField;

#[acloud::data]
pub struct ImportNote {
    pub row: u64,
    pub message: String,
}

const ROWS_AT_ONCE: usize = 200;

#[acloud::data]
#[derive(Default)]
#[serde(default)]
pub struct ImportPart {
    pub from: usize,
    pub first: i64,
    pub statuses: bool,
    pub columns: Vec<ColumnChoice>,
    pub people: Vec<PersonChoice>,
    pub dates: Option<Order>,
    pub types: Vec<TypeChoice>,
}

#[acloud::data]
pub struct ImportNext {
    pub from: usize,
    pub first: i64,
}

#[acloud::data]
pub struct ImportResult {
    pub created: u64,
    pub failed: Vec<ImportNote>,
    pub notes: Vec<ImportNote>,
    pub total: u64,
    pub next: Option<ImportNext>,
}

fn text_of(file: Option<Blob>) -> Result<String> {
    let file = file.ok_or_else(|| fail::invalid("Choose a file.", "Wähle eine Datei."))?;
    if file.size > sheet::MAX_BYTES as u64 {
        return Err(sheet::too_large());
    }
    Ok(String::from_utf8_lossy(&file.bytes()?).into_owned())
}

pub fn from_file(project: i64, file: Option<Blob>, part: &ImportPart) -> Result<ImportResult> {
    import(project, &text_of(file)?, part)
}

pub fn columns_of(project: i64, file: Option<Blob>, part: &ImportPart) -> Result<ImportColumns> {
    preview(project, &text_of(file)?, part)
}

pub fn preview(project: i64, text: &str, part: &ImportPart) -> Result<ImportColumns> {
    let (project_row, _) = access::project(project, Level::Member)?;
    let sheet = Sheet::parse(text, &wishes(project, &part.columns)?)?;
    let sheet = sheet.dated(part.dates);
    let mut found = columns::shown(&sheet);
    found.notes = losses::ahead_of(&project_row, &sheet)?;
    found.types = Kinds::new(config::types(project)?, &sheet, &part.types).unknown;
    found.strangers = People::new(project, &sheet).strangers(&sheet)?;
    if !sheet.is_table() {
        found.columns.clear();
    }
    Ok(found)
}

fn failed_or(error: Error, line: u64) -> Result<ImportNote> {
    match error.kind().status() < 500 {
        true => Ok(ImportNote {
            row: line,
            message: error.message().to_owned(),
        }),
        false => Err(error),
    }
}

fn wishes(project: i64, choices: &[ColumnChoice]) -> Result<Wishes<'_>> {
    let fields = CustomField::query()
        .filter(CustomField::PROJECT_ID.eq(project))
        .all()?;
    Ok(Wishes {
        choices,
        fields: fields.into_iter().map(|field| field.name).collect(),
    })
}

fn created(reading: &mut Reading<'_>, rows: &[(i32, usize)]) -> Result<(u64, Vec<ImportNote>)> {
    let mut failed = Vec::new();
    let mut created = 0;
    for level in rows.chunk_by(|one, next| one.0 == next.0) {
        let mut ready = Vec::new();
        for (_, row) in level {
            match reading.issue(*row) {
                Ok(issue) => ready.push(issue),
                Err(error) => failed.push(failed_or(error, reading.sheet.line(*row))?),
            }
        }
        reading.connect(&mut ready)?;
        created += ready.len() as u64;
        store::all(reading.project, &reading.statuses, ready)?;
    }
    Ok((created, failed))
}

pub fn import(project: i64, text: &str, part: &ImportPart) -> Result<ImportResult> {
    let (project_row, level) = access::project(project, Level::Member)?;
    let sheet = Sheet::parse(text, &wishes(project, &part.columns)?)?;
    let sheet = sheet.dated(part.dates).checked()?;
    if part.statuses && part.from == 0 {
        stages::add(project, &sheet)?;
        missing::add(project, &sheet, &part.types)?;
    }
    let is_renumbered = part.from == 0 && numbers::is_renumbered(&project_row, &sheet)?;
    let mut reading = Reading {
        project: &project_row,
        kinds: Kinds::new(config::types(project)?, &sheet, &part.types),
        numbers: Numbers::begin(&project_row, &sheet, part)?,
        people: People::new(project, &sheet).chosen(&part.people)?,
        belongings: Belongings::of(project)?,
        sheet,
        statuses: config::statuses(project)?,
        starts: HashMap::new(),
        is_trusted: level >= Level::Admin,
        notes: Vec::new(),
    };
    let total = reading.sheet.rows.len();
    let order = reading.order();
    let rest = order.get(part.from..).unwrap_or_default();
    let piece = &rest[..rest.len().min(ROWS_AT_ONCE)];
    let (created, failed) = created(&mut reading, piece)?;
    let from = part.from + piece.len();
    let is_last = from >= total;
    if is_last {
        ties::tie(&mut reading)?;
    }
    let first = reading.numbers.first;
    let mut notes = match part.from {
        0 => losses::of_file(&reading.sheet, is_renumbered),
        _ => Vec::new(),
    };
    notes.append(&mut reading.notes);
    notes.sort_by_key(|note| note.row);
    Ok(ImportResult {
        created,
        failed,
        notes,
        total: total as u64,
        next: (!is_last).then_some(ImportNext { from, first }),
    })
}
