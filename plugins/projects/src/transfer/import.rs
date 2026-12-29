use std::collections::HashMap;

use acloud::Error;
use acloud::blobs::Blob;
use acloud::prelude::*;

use super::belongings::Belongings;
pub use super::columns::ImportColumns;
use super::columns::{self, ColumnChoice, Wishes};
use super::days::Order;
use super::kinds::Kinds;
use super::known::{Known, Sight};
use super::levels::TypeChoice;
use super::missed::{self, Lacking};
use super::numbers::{self, Numbers};
use super::people::{People, PersonChoice};
use super::reading::Reading;
use super::sheet::{self, Sheet};
use super::stages::{self, StageChoice};
use super::{decode, losses, missing, store, ties};
use crate::access::{self, Level};
use crate::project::config;
use crate::tables::{CustomField, Project};
use crate::{fail, secrecy};

#[acloud::data]
#[derive(Clone)]
pub struct ImportNote {
    pub row: u64,
    pub message: String,
    pub n: u64,
}

const ROWS_AT_ONCE: usize = 200;

#[acloud::data]
#[derive(Default, Clone)]
#[serde(default)]
pub struct ImportPart {
    pub from: usize,
    pub first: i64,
    pub statuses: bool,
    pub columns: Vec<ColumnChoice>,
    pub people: Vec<PersonChoice>,
    pub dates: Option<Order>,
    pub types: Vec<TypeChoice>,
    pub stages: Vec<StageChoice>,
}

#[acloud::data]
pub struct ImportNext {
    pub from: usize,
    pub first: i64,
}

#[acloud::data]
pub struct ImportResult {
    pub created: u64,
    pub known: u64,
    pub failed: Vec<ImportNote>,
    pub notes: Vec<ImportNote>,
    pub total: u64,
    pub next: Option<ImportNext>,
}

pub struct Piece {
    pub result: ImportResult,
    pub missed: Vec<Lacking>,
}

pub struct Standing {
    pub is_trusted: bool,
    pub are_people_told: bool,
    pub sight: Sight,
}

impl Standing {
    pub fn mine(project: i64, level: Level) -> Result<Self> {
        Ok(Self {
            is_trusted: level >= Level::Admin,
            are_people_told: false,
            sight: Sight {
                me: access::person(),
                open: secrecy::open(&[(project, level)], &[project])?,
            },
        })
    }
}

pub fn text(bytes: &[u8]) -> Result<String> {
    decode::text(bytes)
}

pub fn text_of(file: &Blob) -> Result<String> {
    if file.size > sheet::MAX_BYTES as u64 {
        return Err(sheet::too_large());
    }
    text(&file.bytes()?)
}

pub fn chosen(file: Option<Blob>) -> Result<Blob> {
    file.ok_or_else(|| fail::invalid("Choose a file.", "Wähle eine Datei."))
}

pub fn columns_of(project: i64, file: Option<Blob>, part: &ImportPart) -> Result<ImportColumns> {
    preview(project, &text_of(&chosen(file)?)?, part)
}

pub fn preview(project: i64, text: &str, part: &ImportPart) -> Result<ImportColumns> {
    let (project_row, level) = access::project(project, Level::Member)?;
    let sheet = Sheet::parse(text, &wishes(project, &part.columns)?)?;
    let sheet = sheet.dated(part.dates);
    let standing = Standing::mine(project, level)?;
    let mut found = columns::shown(&sheet);
    if sheet.has_titles() {
        let known = Known::of(&project_row, &sheet, &standing.sight)?;
        found.notes = losses::ahead_of(&project_row, &sheet, &known)?;
        found.failed = losses::all_skipped(&sheet, &known);
        found.known = known.count();
        found.types = Kinds::new(config::types(project)?, &sheet, &part.types).unknown;
        found.statuses = stages::unknown(&config::statuses(project)?, &sheet);
        found.strangers = People::new(project, &sheet).strangers(&sheet)?;
    }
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
            n: 0,
        }),
        false => Err(error),
    }
}

pub fn fields(project: i64) -> Result<Vec<CustomField>> {
    CustomField::query()
        .filter(CustomField::PROJECT_ID.eq(project))
        .all()
}

fn wishes(project: i64, choices: &[ColumnChoice]) -> Result<Wishes<'_>> {
    let fields = fields(project)?;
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

pub fn read(project: i64, text: &str, part: &ImportPart) -> Result<Sheet> {
    let sheet = Sheet::parse(text, &wishes(project, &part.columns)?)?;
    sheet.dated(part.dates).checked()
}

pub fn prepare(project: i64, sheet: &Sheet, part: &ImportPart) -> Result<()> {
    stages::check(&config::statuses(project)?, &part.stages)?;
    if part.statuses {
        stages::add(project, sheet, &part.stages)?;
        missing::add(project, sheet, &part.types)?;
    }
    Ok(())
}

pub fn import(project: i64, text: &str, part: &ImportPart) -> Result<ImportResult> {
    let (project_row, level) = access::project(project, Level::Member)?;
    let sheet = read(project, text, part)?;
    if part.from == 0 {
        prepare(project, &sheet, part)?;
    }
    let standing = Standing::mine(project, level)?;
    let Piece { mut result, missed } = piece(&project_row, sheet, part, &standing)?;
    result.notes.extend(missed::notes(&missed));
    result.notes.sort_by_key(|note| note.row);
    Ok(result)
}

struct Taken {
    rows: Vec<(i32, usize)>,
    known: u64,
    failed: Vec<ImportNote>,
    next: usize,
}

fn taken(reading: &Reading<'_>, from: usize) -> Taken {
    let mut taken = Taken {
        rows: Vec::new(),
        known: 0,
        failed: Vec::new(),
        next: from,
    };
    let known = reading.numbers.known();
    for (level, row) in reading.order().into_iter().skip(from) {
        if taken.rows.len() == ROWS_AT_ONCE {
            break;
        }
        taken.next += 1;
        if let Some(loss) = losses::skipped(&reading.sheet, known, row) {
            let line = reading.sheet.line(row);
            taken.failed.push(losses::note(line, &loss));
        } else if known.is_new(row) {
            taken.rows.push((level, row));
        } else {
            taken.known += 1;
        }
    }
    taken
}

fn reading<'a>(
    project: &'a Project,
    sheet: Sheet,
    part: &ImportPart,
    standing: &Standing,
) -> Result<Reading<'a>> {
    let id = project.id.get();
    let people = People::new(id, &sheet);
    let known = Known::of(project, &sheet, &standing.sight)?;
    Ok(Reading {
        project,
        kinds: Kinds::new(config::types(id)?, &sheet, &part.types),
        numbers: Numbers::begin(project, &sheet, known, part)?,
        people: match standing.are_people_told {
            true => people.told(&part.people),
            false => people.chosen(&part.people)?,
        },
        belongings: Belongings::of(id)?,
        sheet,
        statuses: config::statuses(id)?,
        stages: part.stages.clone(),
        starts: HashMap::new(),
        is_trusted: standing.is_trusted,
        notes: Vec::new(),
        missed: Vec::new(),
    })
}

fn changed_on_the_way(project: &Project, sheet: &Sheet, sight: &Sight) -> Result<Vec<ImportNote>> {
    let known = Known::of(project, sheet, sight)?;
    let is_renumbered = numbers::is_renumbered(project, sheet, &known)?;
    Ok(losses::of_file(
        sheet,
        &known.new_rows(sheet),
        is_renumbered,
    ))
}

pub fn piece(
    project: &Project,
    sheet: Sheet,
    part: &ImportPart,
    standing: &Standing,
) -> Result<Piece> {
    let mut notes = match part.from {
        0 => changed_on_the_way(project, &sheet, &standing.sight)?,
        _ => Vec::new(),
    };
    let mut reading = reading(project, sheet, part, standing)?;
    let total = reading.sheet.rows.len();
    let taken = taken(&reading, part.from);
    let (created, mut failed) = created(&mut reading, &taken.rows)?;
    failed.extend(taken.failed);
    let is_last = taken.next >= total;
    if is_last {
        ties::tie(&mut reading)?;
    }
    let first = reading.numbers.first;
    if part.from > 0 && part.first != first {
        notes.push(losses::note(0, &losses::renumbered()));
    }
    notes.append(&mut reading.notes);
    notes.sort_by_key(|note| note.row);
    failed.sort_by_key(|note| note.row);
    let result = ImportResult {
        created,
        known: taken.known,
        failed,
        notes,
        total: total as u64,
        next: (!is_last).then_some(ImportNext {
            from: taken.next,
            first,
        }),
    };
    Ok(Piece {
        result,
        missed: reading.missed,
    })
}
