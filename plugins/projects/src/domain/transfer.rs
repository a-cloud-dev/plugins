use std::collections::HashMap;

use serde::Serialize;

use super::Projects;
use super::model::{NewIssue, Role};
use super::search::Search;
use crate::{Error, Result};

pub const MAX_IMPORT_ROWS: usize = 1000;
pub const MAX_IMPORT_BYTES: usize = 1 << 20;
const EXPORT_ROWS: usize = 200;
const HEADER: [&str; 9] = [
    "Key", "Type", "Summary", "Status", "Priority", "Assignee", "Labels", "Points", "Due",
];

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RowFailure {
    pub row: usize,
    pub message: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    pub created: usize,
    pub failed: Vec<RowFailure>,
}

fn safe(cell: &str) -> String {
    if cell.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{cell}")
    } else {
        cell.to_owned()
    }
}

fn priority(text: &str) -> Option<i32> {
    match text.trim().to_lowercase().as_str() {
        "" => None,
        "highest" => Some(5),
        "high" => Some(4),
        "medium" => Some(3),
        "low" => Some(2),
        "lowest" => Some(1),
        other => other.parse().ok().filter(|n| (1..=5).contains(n)),
    }
}

fn column(headers: &csv::StringRecord, name: &str) -> Option<usize> {
    headers
        .iter()
        .position(|header| header.trim().eq_ignore_ascii_case(name))
}

impl Projects {
    pub async fn export_csv(&self, user: i64, query: &str) -> Result<Vec<u8>> {
        let page = self
            .search(
                user,
                &Search {
                    query,
                    offset: 0,
                    limit: EXPORT_ROWS,
                },
            )
            .await?;
        let types: HashMap<i64, String> = sqlx::query_as("SELECT id, name FROM issue_types")
            .fetch_all(&self.db)
            .await?
            .into_iter()
            .collect();
        let statuses: HashMap<i64, String> = sqlx::query_as("SELECT id, name FROM statuses")
            .fetch_all(&self.db)
            .await?
            .into_iter()
            .collect();
        let mut writer = csv::Writer::from_writer(Vec::new());
        let failed = |_| Error::invalid("export", "the file could not be written");
        writer.write_record(HEADER).map_err(failed)?;
        for issue in &page.issues {
            let record = [
                issue.key.clone(),
                types.get(&issue.type_id).cloned().unwrap_or_default(),
                safe(&issue.summary),
                statuses.get(&issue.status_id).cloned().unwrap_or_default(),
                issue.priority.to_string(),
                safe(&issue.assignee_name.clone().unwrap_or_default()),
                safe(&issue.labels.join(" ")),
                issue.points.map(|p| p.to_string()).unwrap_or_default(),
                issue.due_date.clone().unwrap_or_default(),
            ];
            writer.write_record(&record).map_err(failed)?;
        }
        writer
            .into_inner()
            .map_err(|_| Error::invalid("export", "the file could not be written"))
    }

    pub async fn import_csv(&self, user: i64, project: i64, data: &[u8]) -> Result<Imported> {
        self.require(user, project, Role::Member).await?;
        if data.len() > MAX_IMPORT_BYTES {
            return Err(Error::invalid("file", "the file is larger than 1 MiB"));
        }
        let mut reader = csv::ReaderBuilder::new().flexible(true).from_reader(data);
        let headers = reader
            .headers()
            .map_err(|_| Error::invalid("file", "the file is not valid CSV"))?
            .clone();
        let summary = column(&headers, "summary")
            .ok_or_else(|| Error::invalid("file", "a Summary column is required"))?;
        let [kind, priority_at, labels, points, due] =
            ["type", "priority", "labels", "points", "due"].map(|name| column(&headers, name));
        let (types, fallback) = self.import_types(project).await?;
        let mut done = Imported {
            created: 0,
            failed: Vec::new(),
        };
        let columns = Columns {
            summary,
            kind,
            priority: priority_at,
            labels,
            points,
            due,
        };
        for (index, record) in reader.records().enumerate() {
            let row = index + 2;
            if index >= MAX_IMPORT_ROWS {
                done.failed.push(RowFailure {
                    row,
                    message: format!("only {MAX_IMPORT_ROWS} rows are imported at once"),
                });
                break;
            }
            let outcome = match record {
                Ok(record) => {
                    self.import_row(user, project, &columns, &types, fallback, &record)
                        .await
                }
                Err(_) => Err("the row is not valid CSV".to_owned()),
            };
            match outcome {
                Ok(()) => done.created += 1,
                Err(message) => done.failed.push(RowFailure { row, message }),
            }
        }
        Ok(done)
    }

    async fn import_types(&self, project: i64) -> Result<(HashMap<String, i64>, i64)> {
        let types: HashMap<String, i64> = sqlx::query_as::<_, (i64, String)>(
            "SELECT id, lower(name) FROM issue_types WHERE project_id = $1 AND level > 0",
        )
        .bind(project)
        .fetch_all(&self.db)
        .await?
        .into_iter()
        .map(|(id, name)| (name, id))
        .collect();
        let fallback = types
            .get("task")
            .or_else(|| types.values().min())
            .copied()
            .ok_or_else(|| Error::invalid("file", "the project has no issue types"))?;
        Ok((types, fallback))
    }

    async fn import_row(
        &self,
        user: i64,
        project: i64,
        columns: &Columns,
        types: &HashMap<String, i64>,
        fallback: i64,
        record: &csv::StringRecord,
    ) -> std::result::Result<(), String> {
        let cell = |at: Option<usize>| at.and_then(|i| record.get(i)).unwrap_or("").trim();
        let type_id = match cell(columns.kind) {
            "" => fallback,
            name => *types
                .get(&name.to_lowercase())
                .ok_or_else(|| format!("unknown type {name}"))?,
        };
        let input = NewIssue {
            type_id,
            summary: cell(Some(columns.summary)).to_owned(),
            description: None,
            priority: priority(cell(columns.priority)),
            assignee_id: None,
            parent_id: None,
            sprint_id: None,
            status_id: None,
            labels: cell(columns.labels)
                .split([' ', ','])
                .filter(|label| !label.is_empty())
                .map(str::to_owned)
                .collect(),
            due_date: Some(cell(columns.due).to_owned()).filter(|d| !d.is_empty()),
            points: cell(columns.points).replace(',', ".").parse().ok(),
            component_ids: Vec::new(),
            version_ids: Vec::new(),
        };
        self.create_issue(user, project, &input)
            .await
            .map(drop)
            .map_err(|error| error.to_string())
    }
}

struct Columns {
    summary: usize,
    kind: Option<usize>,
    priority: Option<usize>,
    labels: Option<usize>,
    points: Option<usize>,
    due: Option<usize>,
}
