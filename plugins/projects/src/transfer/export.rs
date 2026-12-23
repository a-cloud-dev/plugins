use acloud::blobs::Blob;
use acloud::prelude::*;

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

pub fn csv(query: &str) -> Result<String> {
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
    let names = Lookup::of(&rows)?;
    written(&rows, &names).ok_or_else(|| acloud::Error::internal("the export could not be written"))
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

pub fn file(query: &str) -> Result<Blob> {
    kept("issues.csv", &csv(query)?)
}
