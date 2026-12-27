use acloud::blobs::Blob;
use acloud::prelude::*;

use super::excel::{self, Cell, Column};
use super::whole;
use crate::access::Visible;
use crate::dates;
use crate::issue::rows::{self, IssueRow};
use crate::lookup::Lookup;
use crate::search::run::{self, Wanted};
use crate::work::jobs;

const EXPORT_ROWS: usize = 5_000;
const KEPT_SECONDS: i64 = 3_600;

pub fn safe(cell: &str) -> String {
    if cell.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{cell}")
    } else {
        cell.to_owned()
    }
}

fn record(row: &IssueRow, names: &Lookup) -> [String; 10] {
    [
        row.key.clone(),
        names.kind(row.type_id),
        safe(&row.summary),
        names.status(row.status_id),
        row.priority.to_string(),
        safe(row.assignee_name.as_deref().unwrap_or("")),
        safe(&row.labels.join(" ")),
        row.points.map(|p| p.to_string()).unwrap_or_default(),
        row.due_date.clone().unwrap_or_default(),
        row.parent_key.clone().unwrap_or_default(),
    ]
}

fn written(rows: &[IssueRow], names: &Lookup) -> Option<String> {
    let header = [
        "Key", "Type", "Summary", "Status", "Priority", "Assignee", "Labels", "Points", "Due",
        "Parent",
    ];
    let lines = rows.iter().map(|row| record(row, names));
    table(
        &std::iter::once(header.map(str::to_owned))
            .chain(lines)
            .collect::<Vec<_>>(),
    )
}

fn gathered(query: &str) -> Result<Vec<IssueRow>> {
    let visible = Visible::load()?;
    let mut rows = Vec::new();
    loop {
        let wanted = Wanted {
            query,
            offset: rows.len(),
            limit: run::MAX_PAGE,
        };
        let (ids, _) = run::ids(&wanted, &visible)?;
        let last = ids.len() < run::MAX_PAGE;
        rows.extend(rows::load(&ids)?);
        if last || rows.len() >= EXPORT_ROWS {
            break;
        }
    }
    Ok(rows)
}

pub fn csv(query: &str) -> Result<String> {
    let rows = gathered(query)?;
    let names = Lookup::of(&rows)?;
    written(&rows, &names).ok_or_else(|| acloud::Error::internal("the export could not be written"))
}

pub fn whole(query: &str) -> Result<String> {
    let rows = gathered(query)?;
    let names = Lookup::of(&rows)?;
    whole::csv(&rows, &names)?
        .ok_or_else(|| acloud::Error::internal("the export could not be written"))
}

pub fn table<const N: usize>(rows: &[[String; N]]) -> Option<String> {
    let mut out = csv::Writer::from_writer(Vec::new());
    for row in rows {
        out.write_record(row).ok()?;
    }
    String::from_utf8(out.into_inner().ok()?).ok()
}

pub fn kept(name: &str, text: &str) -> Result<Blob> {
    let made = acloud::blobs::store(name, "text/csv", text.as_bytes())?;
    kept_for_now(&made)?;
    Ok(made)
}

pub fn kept_for_now(made: &Blob) -> Result<()> {
    made.keep()?;
    let gone = Timestamp::from_unix_seconds(dates::now() + KEPT_SECONDS);
    jobs::DROP_EXPORT.at(gone).enqueue(&made.id)
}

const COLUMNS: [Column; 14] = [
    column("Key", 11),
    column("Type", 12),
    column("Summary", 60),
    column("Status", 16),
    column("Priority", 10),
    column("Assignee", 20),
    column("Labels", 20),
    column("Points", 8),
    column("Start", 12),
    column("Due", 12),
    column("Parent", 11),
    column("Created", 12),
    column("Updated", 12),
    column("Project", 10),
];

const fn column(title: &'static str, width: u32) -> Column {
    Column { title, width }
}

pub fn priority(value: i32) -> &'static str {
    match value {
        5 => "Highest",
        4 => "High",
        2 => "Low",
        1 => "Lowest",
        _ => "Medium",
    }
}

fn cells(row: &IssueRow, names: &Lookup) -> [Cell; 14] {
    [
        Cell::text(&row.key),
        Cell::text(&names.kind(row.type_id)),
        Cell::text(&row.summary),
        Cell::text(&names.status(row.status_id)),
        Cell::text(priority(row.priority)),
        Cell::text(row.assignee_name.as_deref().unwrap_or_default()),
        Cell::text(&row.labels.join(" ")),
        row.points.map_or(Cell::Empty, Cell::Number),
        Cell::date(row.start_date.as_deref()),
        Cell::date(row.due_date.as_deref()),
        Cell::text(row.parent_key.as_deref().unwrap_or_default()),
        Cell::Day(row.created_at),
        Cell::Day(row.updated_at),
        Cell::text(&row.project_key),
    ]
}

fn workbook(query: &str) -> Result<Blob> {
    let rows = gathered(query)?;
    let names = Lookup::of(&rows)?;
    let lines: Vec<_> = rows.iter().map(|row| cells(row, &names)).collect();
    let bytes = excel::of("Issues", &COLUMNS, &lines)?;
    let made = acloud::blobs::store("issues.xlsx", excel::MEDIA, &bytes)?;
    kept_for_now(&made)?;
    Ok(made)
}

pub fn name(wanted: &str) -> &'static str {
    match wanted {
        "" => "",
        "excel" => "issues.xlsx",
        "whole" => "issues-all-fields.csv",
        _ => "issues.csv",
    }
}

pub fn file(wanted: &str, query: &str) -> Result<Blob> {
    match wanted {
        "excel" => workbook(query),
        "whole" => kept("issues-all-fields.csv", &whole(query)?),
        _ => kept("issues.csv", &csv(query)?),
    }
}
