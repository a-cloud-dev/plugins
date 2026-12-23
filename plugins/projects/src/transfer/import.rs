use std::collections::HashMap;

use acloud::prelude::*;

use crate::access::{self, Level};
use crate::issue::create::{self, Draft};
use crate::project::config;
use crate::tables::{IssueType, NewIssue, Project, Status};
use crate::transfer::store;
use crate::{dates, fail};
use acloud::Error;
use acloud::blobs::Blob;
use acloud::serde_json::{Value, json};

const MAX_BYTES: usize = 1_048_576;
const MAX_ROWS: usize = 1000;

#[acloud::data]
pub struct ImportFailure {
    pub row: u64,
    pub message: String,
}

#[acloud::data]
pub struct ImportResult {
    pub created: u64,
    pub failed: Vec<ImportFailure>,
}

struct Columns(HashMap<String, usize>);

impl Columns {
    fn read<'a>(&self, row: &'a csv::StringRecord, name: &str) -> &'a str {
        self.0
            .get(name)
            .and_then(|&at| row.get(at))
            .map_or("", str::trim)
    }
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
        .find(|t| t.name.eq_ignore_ascii_case(name))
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

fn paragraphs(text: &str) -> Option<Value> {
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

fn draft(columns: &Columns, row: &csv::StringRecord, types: &[IssueType]) -> Result<Draft> {
    let points = columns.read(row, "points");
    let points = match points.is_empty() {
        true => None,
        false => Some(
            points
                .replace(',', ".")
                .parse()
                .map_err(|_| fail::invalid("Points are a number.", "Punkte sind eine Zahl."))?,
        ),
    };
    let due = columns.read(row, "due");
    let labels = columns
        .read(row, "labels")
        .split([' ', ','])
        .filter(|l| !l.is_empty())
        .map(str::to_owned)
        .collect();
    Ok(Draft {
        type_id: kind_of(types, columns.read(row, "type"))?,
        summary: columns.read(row, "summary").to_owned(),
        description: paragraphs(columns.read(row, "description")),
        priority: priority_of(columns.read(row, "priority"))?,
        labels,
        points,
        due_date: (!due.is_empty())
            .then(|| dates::checked_date(due))
            .transpose()?,
        ..Draft::default()
    })
}

fn broken() -> acloud::Error {
    fail::invalid(
        "This is not a readable CSV file.",
        "Das ist keine lesbare CSV-Datei.",
    )
}

fn parse(text: &str) -> Result<(Columns, Vec<csv::StringRecord>)> {
    if text.len() > MAX_BYTES {
        return Err(too_large());
    }
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.trim_start_matches('\u{feff}').as_bytes());
    let header = reader.headers().map_err(|_| broken())?;
    let columns: HashMap<String, usize> = header
        .iter()
        .enumerate()
        .map(|(at, name)| (name.trim().to_lowercase(), at))
        .collect();
    if !columns.contains_key("summary") {
        return Err(fail::invalid(
            "A Summary column is required.",
            "Eine Spalte Summary ist nötig.",
        ));
    }
    let rows: std::result::Result<Vec<_>, _> = reader.records().take(MAX_ROWS + 1).collect();
    let rows = rows.map_err(|_| broken())?;
    if rows.len() > MAX_ROWS {
        return Err(fail::invalid(
            "Only 1000 rows are imported at once.",
            "Es werden nur 1000 Zeilen auf einmal importiert.",
        ));
    }
    Ok((Columns(columns), rows))
}

pub fn from_file(project: i64, file: Option<Blob>) -> Result<ImportResult> {
    let file = file.ok_or_else(|| fail::invalid("Choose a CSV file.", "Wähle eine CSV-Datei."))?;
    if file.size > MAX_BYTES as u64 {
        return Err(too_large());
    }
    let bytes = file.bytes()?;
    import(project, &String::from_utf8_lossy(&bytes))
}

fn too_large() -> Error {
    fail::invalid(
        "The file is larger than 1 MiB.",
        "Die Datei ist größer als 1 MiB.",
    )
}

struct Checked<'a> {
    project: &'a Project,
    status: &'a Status,
    types: &'a [IssueType],
}

impl Checked<'_> {
    fn issue(&self, columns: &Columns, row: &csv::StringRecord) -> Result<NewIssue> {
        let draft = draft(columns, row, self.types)?;
        create::plain(self.project.id.get(), &draft, self.status)
    }
}

pub fn import(project: i64, text: &str) -> Result<ImportResult> {
    let (project_row, _) = access::project(project, Level::Member)?;
    let (columns, rows) = parse(text)?;
    let types = config::types(project)?;
    let status = create::start_status(project, None)?;
    let checked = Checked {
        project: &project_row,
        status: &status,
        types: &types,
    };
    let mut ready = Vec::new();
    let mut failed = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        match checked.issue(&columns, row) {
            Ok(issue) => ready.push(issue),
            Err(error) if error.kind().status() < 500 => failed.push(ImportFailure {
                row: index as u64 + 2,
                message: error.message().to_owned(),
            }),
            Err(error) => return Err(error),
        }
    }
    let created = ready.len() as u64;
    store::all(&project_row, &status, ready)?;
    Ok(ImportResult { created, failed })
}
