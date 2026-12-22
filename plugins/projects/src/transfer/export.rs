use acloud::prelude::*;

use crate::access::Visible;
use crate::issue::rows::{self, IssueRow};
use crate::lookup::Lookup;
use crate::search::run::{self, Wanted};

const EXPORT_ROWS: usize = 200;

fn safe(cell: &str) -> String {
    if cell.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{cell}")
    } else {
        cell.to_owned()
    }
}

fn record(row: &IssueRow, names: &Lookup) -> [String; 9] {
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
    ]
}

fn written(rows: &[IssueRow], names: &Lookup) -> Option<String> {
    let mut out = csv::Writer::from_writer(Vec::new());
    let header = [
        "Key", "Type", "Summary", "Status", "Priority", "Assignee", "Labels", "Points", "Due",
    ];
    out.write_record(header).ok()?;
    for row in rows {
        out.write_record(record(row, names)).ok()?;
    }
    String::from_utf8(out.into_inner().ok()?).ok()
}

pub fn csv(query: &str) -> Result<String> {
    let visible = Visible::load()?;
    let wanted = Wanted {
        query,
        offset: 0,
        limit: EXPORT_ROWS,
    };
    let (ids, _) = run::ids(&wanted, &visible)?;
    let rows = rows::load(&ids)?;
    let names = Lookup::of(&rows)?;
    written(&rows, &names).ok_or_else(|| acloud::Error::internal("the export could not be written"))
}
