use std::collections::{HashMap, HashSet};

use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::columns::{self, ColumnChoice, ImportColumns};
use super::kinds::Kinds;
use super::markdown;
use super::said;
use super::sheet::{self, Sheet};
use super::stages::{self, plain_name};
use super::store::{self, Ready};
use crate::access::{self, Level};
use crate::fail;
use crate::issue::create::{self, Draft};
use crate::project::{config, members};
use crate::tables::{Project, Status};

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

fn priority_of(text: &str) -> Result<Option<i32>> {
    if ["", "none", "no priority"].contains(&text.to_lowercase().as_str()) {
        return Ok(None);
    }
    let word = match text.to_lowercase().as_str() {
        "lowest" => Some(1),
        "low" => Some(2),
        "medium" => Some(3),
        "high" => Some(4),
        "highest" | "urgent" => Some(5),
        other => other.parse().ok().filter(|n| (1..=5).contains(n)),
    };
    word.map(Some)
        .ok_or_else(|| fail::invalid("The priority is 1 to 5.", "Die Priorität ist 1 bis 5."))
}

pub fn paragraphs(text: &str) -> Option<Value> {
    if text.is_empty() {
        return None;
    }
    let lines: Vec<Value> = text
        .lines()
        .map(|line| match line.trim() {
            "" => json!({"type": "paragraph"}),
            words => json!({"type": "paragraph", "content": [{"type": "text", "text": words}]}),
        })
        .collect();
    Some(json!({"type": "doc", "content": lines}))
}

fn draft(sheet: &Sheet, row: usize, type_id: i64) -> Result<Draft> {
    let points = sheet.read(row, "points").replace(',', ".");
    let points = (!points.is_empty())
        .then(|| points.parse())
        .transpose()
        .map_err(|_| fail::invalid("Points are a number.", "Punkte sind eine Zahl."))?;
    Ok(Draft {
        type_id,
        summary: sheet.read(row, "summary").to_owned(),
        description: match sheet.is_foreign() {
            true => markdown::document(sheet.read(row, "description")),
            false => paragraphs(sheet.read(row, "description")),
        },
        priority: priority_of(sheet.read(row, "priority"))?,
        labels: sheet.labels(row),
        points,
        ..Draft::default()
    })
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

pub fn columns_of(project: i64, file: Option<Blob>) -> Result<ImportColumns> {
    access::require(project, Level::Member)?;
    let sheet = Sheet::parse(&text_of(file)?, &[])?;
    let mut found = columns::shown(&sheet);
    if !sheet.is_table() {
        found.columns.clear();
    }
    Ok(found)
}

struct Reading<'a> {
    project: &'a Project,
    sheet: Sheet,
    kinds: Kinds,
    statuses: Vec<Status>,
    starts: HashMap<i64, Status>,
    people: HashMap<String, Option<String>>,
    notes: Vec<ImportNote>,
}

impl Reading<'_> {
    fn note(&mut self, row: usize, english: &str, german: &str) {
        let message = fail::invalid(english, german).message().to_owned();
        self.notes.push(ImportNote {
            row: self.sheet.line(row),
            message,
        });
    }

    fn person(&mut self, row: usize) -> Result<Option<String>> {
        let names: Vec<String> = self
            .sheet
            .all(row, "assignee")
            .filter(|name| !name.eq_ignore_ascii_case("unassigned"))
            .map(str::to_owned)
            .collect();
        for name in &names {
            if !self.people.contains_key(name) {
                let found = members::named(self.project.id.get(), name)?;
                self.people.insert(name.clone(), found);
            }
            if let Some(Some(found)) = self.people.get(name) {
                return Ok(Some(found.clone()));
            }
        }
        if let Some(name) = names.first() {
            self.note(
                row,
                &format!("{name} is not a member and was left out."),
                &format!("{name} ist kein Mitglied und wurde weggelassen."),
            );
        }
        Ok(None)
    }

    fn day(&mut self, row: usize, name: &str) -> Result<Option<String>> {
        let text = self.sheet.read(row, name).to_owned();
        if text.is_empty() {
            return Ok(None);
        }
        match sheet::date(&text) {
            Err(_) if self.sheet.is_foreign() => {
                self.note(
                    row,
                    &format!("The date {text} is not readable and was left out."),
                    &format!("Das Datum {text} ist nicht lesbar und wurde weggelassen."),
                );
                Ok(None)
            }
            day => day.map(Some),
        }
    }

    fn start(&mut self, kind: i64) -> Result<Status> {
        if let Some(status) = self.starts.get(&kind) {
            return Ok(status.clone());
        }
        let status = create::start_status(self.project.id.get(), Some(kind), None)?;
        self.starts.insert(kind, status.clone());
        Ok(status)
    }

    fn status(&mut self, row: usize, start: &Status) -> Status {
        if !self.sheet.read(row, "completed").is_empty() {
            return stages::alike(&self.statuses, "done", start).clone();
        }
        let name = self.sheet.read(row, "status").to_owned();
        let known = self
            .statuses
            .iter()
            .find(|status| plain_name(&status.name) == plain_name(&name));
        if let Some(status) = known {
            return status.clone();
        }
        let used = stages::alike(&self.statuses, &name, start).clone();
        if !name.is_empty() && !stages::is_plain(&name) {
            self.note(
                row,
                &format!("The project has no status {name}, {} was used.", used.name),
                &format!(
                    "Das Projekt hat keinen Status {name}, verwendet wurde {}.",
                    used.name
                ),
            );
        }
        used
    }

    fn kind(&mut self, row: usize) -> Result<(i64, i32)> {
        let name = self.sheet.read(row, "type").to_owned();
        let kind = self.kinds.of(&self.sheet, row)?;
        let (id, level, used) = (kind.id.get(), kind.level, kind.name.clone());
        if !self.kinds.is_known(&name) {
            self.note(
                row,
                &format!("The project has no type {name}, {used} was used."),
                &format!("Das Projekt hat keinen Typ {name}, verwendet wurde {used}."),
            );
        }
        Ok((id, level))
    }

    fn issue(&mut self, row: usize) -> Result<Ready> {
        let (kind, level) = self.kind(row)?;
        let mut draft = draft(&self.sheet, row, kind)?;
        draft.due_date = self.day(row, "due")?;
        draft.start_date = self.day(row, "start")?;
        let start = self.start(draft.type_id)?;
        create::plain(self.project.id.get(), &draft, &start)?;
        draft.assignee_id = Some(self.person(row)?);
        let status = self.status(row, &start);
        Ok(Ready {
            row,
            level,
            comments: said::read(&self.sheet, row),
            issue: create::plain(self.project.id.get(), &draft, &status)?,
        })
    }

    fn order(&self) -> Vec<(i32, usize)> {
        let level = |row| self.kinds.of(&self.sheet, row).map_or(0, |kind| kind.level);
        let rows = 0..self.sheet.rows.len();
        let mut order: Vec<_> = rows.map(|row| (level(row), row)).collect();
        order.sort_unstable();
        order
    }

    fn number_of(&self, row: usize, key: &str, first: i64) -> Option<i64> {
        if let Some(row) = self.kinds.row_of(&self.sheet, row) {
            return Some(first + row as i64);
        }
        let (project, number) = key.rsplit_once('-')?;
        let is_here = project.eq_ignore_ascii_case(&self.project.key);
        number.parse().ok().filter(|_| is_here)
    }

    fn connect(&mut self, ready: &mut [Ready], first: i64) -> Result<()> {
        let wanted: Vec<(String, Option<i64>)> = ready
            .iter()
            .map(|one| {
                let key = Kinds::parent_key(&self.sheet, one.row);
                let number = self.number_of(one.row, &key, first);
                (key, number)
            })
            .collect();
        let numbers: HashSet<i64> = wanted.iter().filter_map(|(_, number)| *number).collect();
        let found = store::numbered(self.project.id.get(), numbers)?;
        for (one, (key, number)) in ready.iter_mut().zip(&wanted) {
            let parent = number.and_then(|number| found.get(&number)).filter(|held| {
                let level = self.kinds.level(held.type_id);
                level.is_some_and(|level| level + 1 == one.level)
            });
            one.issue.parent_id = parent.map(|held| held.id.get());
            if !key.is_empty() && parent.is_none() {
                let shown = key.to_uppercase();
                self.note(
                    one.row,
                    &format!("The parent {shown} does not fit and was left out."),
                    &format!("Der Elternvorgang {shown} passt nicht und wurde weggelassen."),
                );
            }
        }
        Ok(())
    }
}

fn started(project: &Project, total: usize, part: &ImportPart) -> Result<i64> {
    let total = total as i64;
    if part.from == 0 {
        return Ok(create::reserve_numbers(project.id.get(), total)? - total + 1);
    }
    if part.first < 1 || part.first + total - 1 > project.issue_counter {
        return Err(fail::not_found());
    }
    Ok(part.first)
}

pub fn import(project: i64, text: &str, part: &ImportPart) -> Result<ImportResult> {
    let (project_row, _) = access::project(project, Level::Member)?;
    let sheet = Sheet::parse(text, &part.columns)?.checked()?;
    if part.statuses && part.from == 0 {
        stages::add(project, &sheet)?;
    }
    let mut reading = Reading {
        project: &project_row,
        kinds: Kinds::new(config::types(project)?, &sheet),
        sheet,
        statuses: config::statuses(project)?,
        starts: HashMap::new(),
        people: HashMap::new(),
        notes: Vec::new(),
    };
    let total = reading.sheet.rows.len();
    let first = started(&project_row, total, part)?;
    let order = reading.order();
    let rest = order.get(part.from..).unwrap_or_default();
    let piece = &rest[..rest.len().min(ROWS_AT_ONCE)];
    let mut failed = Vec::new();
    let mut created = 0;
    for level in piece.chunk_by(|one, next| one.0 == next.0) {
        let mut ready = Vec::new();
        for (_, row) in level {
            match reading.issue(*row) {
                Ok(issue) => ready.push(issue),
                Err(error) if error.kind().status() < 500 => failed.push(ImportNote {
                    row: reading.sheet.line(*row),
                    message: error.message().to_owned(),
                }),
                Err(error) => return Err(error),
            }
        }
        reading.connect(&mut ready, first)?;
        created += ready.len() as u64;
        store::all(&project_row, &reading.statuses, ready, first)?;
    }
    let mut notes = reading.notes;
    notes.sort_by_key(|note| note.row);
    let from = part.from + piece.len();
    Ok(ImportResult {
        created,
        failed,
        notes,
        total: total as u64,
        next: (from < total).then_some(ImportNext { from, first }),
    })
}
