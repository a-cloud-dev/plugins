use std::collections::{HashMap, HashSet};

use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::sheet::{self, Sheet};
use super::store::{self, Ready};
use crate::access::{self, Level};
use crate::fail;
use crate::issue::create::{self, Draft};
use crate::project::{config, members};
use crate::tables::{IssueType, Project, Status};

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
}

#[acloud::data]
pub struct ImportResult {
    pub created: u64,
    pub failed: Vec<ImportNote>,
    pub notes: Vec<ImportNote>,
    pub total: u64,
    pub next: Option<ImportPart>,
}

fn plain_name(name: &str) -> String {
    let letters = name.chars().filter(|c| c.is_alphanumeric());
    letters.flat_map(char::to_lowercase).collect()
}

fn kind_of(types: &[IssueType], name: &str) -> Result<i64> {
    if name.is_empty() {
        let plain = types.iter().filter(|t| t.level > 0);
        let task = types.iter().find(|t| t.name == "Task");
        let found = task.or_else(|| plain.min_by_key(|t| t.id));
        return found
            .map(|t| t.id.get())
            .ok_or_else(|| fail::invalid("Unknown type.", "Unbekannter Typ."));
    }
    types
        .iter()
        .find(|t| plain_name(&t.name) == plain_name(name))
        .map(|t| t.id.get())
        .ok_or_else(|| {
            fail::invalid(
                &format!("Unknown type {name}."),
                &format!("Unbekannter Typ {name}."),
            )
        })
}

fn priority_of(text: &str) -> Result<Option<i32>> {
    if text.is_empty() {
        return Ok(None);
    }
    let word = match text.to_lowercase().as_str() {
        "lowest" => Some(1),
        "low" => Some(2),
        "medium" => Some(3),
        "high" => Some(4),
        "highest" => Some(5),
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

fn draft(sheet: &Sheet, row: usize, types: &[IssueType]) -> Result<Draft> {
    let points = sheet.read(row, "points").replace(',', ".");
    let points = (!points.is_empty())
        .then(|| points.parse())
        .transpose()
        .map_err(|_| fail::invalid("Points are a number.", "Punkte sind eine Zahl."))?;
    let due = sheet.read(row, "due");
    let labels = sheet
        .all(row, "labels")
        .flat_map(|cell| cell.split([' ', ',']))
        .filter(|label| !label.is_empty())
        .map(str::to_owned)
        .collect();
    Ok(Draft {
        type_id: kind_of(types, sheet.read(row, "type"))?,
        summary: sheet.read(row, "summary").to_owned(),
        description: paragraphs(sheet.read(row, "description")),
        priority: priority_of(sheet.read(row, "priority"))?,
        labels,
        points,
        due_date: (!due.is_empty()).then(|| sheet::date(due)).transpose()?,
        ..Draft::default()
    })
}

pub fn from_file(project: i64, file: Option<Blob>, part: &ImportPart) -> Result<ImportResult> {
    let file = file.ok_or_else(|| fail::invalid("Choose a CSV file.", "Wähle eine CSV-Datei."))?;
    if file.size > sheet::MAX_BYTES as u64 {
        return Err(sheet::too_large());
    }
    let bytes = file.bytes()?;
    import(project, &String::from_utf8_lossy(&bytes), part)
}

struct Reading<'a> {
    project: &'a Project,
    sheet: Sheet,
    types: Vec<IssueType>,
    statuses: Vec<Status>,
    starts: HashMap<i64, Status>,
    people: HashMap<String, Option<String>>,
    notes: Vec<ImportNote>,
}

impl Reading<'_> {
    fn note(&mut self, row: usize, english: &str, german: &str) {
        let message = fail::invalid(english, german).message().to_owned();
        self.notes.push(ImportNote {
            row: row as u64 + 2,
            message,
        });
    }

    fn person(&mut self, row: usize) -> Result<Option<String>> {
        let name = self.sheet.read(row, "assignee").to_owned();
        if name.is_empty() || name.eq_ignore_ascii_case("unassigned") {
            return Ok(None);
        }
        if !self.people.contains_key(&name) {
            let found = members::named(self.project.id.get(), &name)?;
            self.people.insert(name.clone(), found);
        }
        let found = self.people.get(&name).cloned().flatten();
        if found.is_none() {
            self.note(
                row,
                &format!("{name} is not a member and was left out."),
                &format!("{name} ist kein Mitglied und wurde weggelassen."),
            );
        }
        Ok(found)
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
        let name = self.sheet.read(row, "status").to_owned();
        let known = self
            .statuses
            .iter()
            .find(|status| plain_name(&status.name) == plain_name(&name));
        if let Some(status) = known {
            return status.clone();
        }
        if !name.is_empty() {
            self.note(
                row,
                &format!("The project has no status {name}, {} was used.", start.name),
                &format!(
                    "Das Projekt hat keinen Status {name}, verwendet wurde {}.",
                    start.name
                ),
            );
        }
        start.clone()
    }

    fn issue(&mut self, row: usize) -> Result<Ready> {
        let mut draft = draft(&self.sheet, row, &self.types)?;
        let start = self.start(draft.type_id)?;
        create::plain(self.project.id.get(), &draft, &start)?;
        draft.assignee_id = Some(self.person(row)?);
        let status = self.status(row, &start);
        Ok(Ready {
            row,
            level: self.level(row),
            issue: create::plain(self.project.id.get(), &draft, &status)?,
        })
    }

    fn level(&self, row: usize) -> i32 {
        let id = kind_of(&self.types, self.sheet.read(row, "type")).ok();
        let kind = self.types.iter().find(|kind| Some(kind.id.get()) == id);
        kind.map_or(0, |kind| kind.level)
    }

    fn order(&self) -> Vec<(i32, usize)> {
        let mut order: Vec<_> = (0..self.sheet.rows.len())
            .map(|row| (self.level(row), row))
            .collect();
        order.sort_unstable();
        order
    }

    fn own_keys(&self) -> HashMap<String, usize> {
        let mut keys = HashMap::new();
        for row in 0..self.sheet.rows.len() {
            for name in ["key", "id"] {
                let own = self.sheet.read(row, name);
                if !own.is_empty() {
                    keys.insert(own.to_lowercase(), row);
                }
            }
        }
        keys
    }

    fn number_of(&self, key: &str, keys: &HashMap<String, usize>, first: i64) -> Option<i64> {
        if let Some(row) = keys.get(key) {
            return Some(first + *row as i64);
        }
        let (project, number) = key.rsplit_once('-')?;
        let is_here = project.eq_ignore_ascii_case(&self.project.key);
        number.parse().ok().filter(|_| is_here)
    }

    fn connect(
        &mut self,
        ready: &mut [Ready],
        keys: &HashMap<String, usize>,
        first: i64,
    ) -> Result<()> {
        let wanted: Vec<(String, Option<i64>)> = ready
            .iter()
            .map(|one| {
                let key = self.sheet.read(one.row, "parent").to_lowercase();
                let number = self.number_of(&key, keys, first);
                (key, number)
            })
            .collect();
        let numbers: HashSet<i64> = wanted.iter().filter_map(|(_, number)| *number).collect();
        let found = store::numbered(self.project.id.get(), numbers)?;
        for (one, (key, number)) in ready.iter_mut().zip(&wanted) {
            let parent = number.and_then(|number| found.get(&number)).filter(|held| {
                let kind = self.types.iter().find(|kind| kind.id.get() == held.type_id);
                kind.is_some_and(|kind| kind.level + 1 == one.level)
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
    let mut reading = Reading {
        project: &project_row,
        sheet: Sheet::parse(text)?,
        types: config::types(project)?,
        statuses: config::statuses(project)?,
        starts: HashMap::new(),
        people: HashMap::new(),
        notes: Vec::new(),
    };
    let total = reading.sheet.rows.len();
    let first = started(&project_row, total, part)?;
    let keys = reading.own_keys();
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
                    row: *row as u64 + 2,
                    message: error.message().to_owned(),
                }),
                Err(error) => return Err(error),
            }
        }
        reading.connect(&mut ready, &keys, first)?;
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
        next: (from < total).then_some(ImportPart { from, first }),
    })
}
