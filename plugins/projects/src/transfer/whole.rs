use std::collections::HashMap;

use acloud::prelude::*;
use acloud::serde_json::Value;

use super::export::{priority, safe};
use super::markup;
use super::pieces::{self, Comment, Core, Work};
use crate::dates;
use crate::issue::rows::IssueRow;
use crate::lookup::Lookup;
use crate::names::Names;

struct Column {
    title: String,
    cells: Vec<Vec<String>>,
}

struct Sheet {
    rows: usize,
    columns: Vec<Column>,
    places: HashMap<String, usize>,
}

impl Sheet {
    fn put(&mut self, title: &str, row: usize, cell: impl Into<String>) {
        let cell = cell.into();
        let at = match self.places.get(title) {
            Some(at) => *at,
            None => self.begin(title),
        };
        if !cell.is_empty() {
            self.columns[at].cells[row].push(cell);
        }
    }

    fn begin(&mut self, title: &str) -> usize {
        self.columns.push(Column {
            title: title.to_owned(),
            cells: vec![Vec::new(); self.rows],
        });
        self.places.insert(title.to_owned(), self.columns.len() - 1);
        self.columns.len() - 1
    }

    fn written(&self) -> Option<String> {
        let widths: Vec<usize> = self
            .columns
            .iter()
            .map(|column| column.cells.iter().map(Vec::len).max().unwrap_or(0).max(1))
            .collect();
        let mut out = csv::Writer::from_writer(Vec::new());
        for (column, width) in self.columns.iter().zip(&widths) {
            for _ in 0..*width {
                out.write_field(safe(&column.title)).ok()?;
            }
        }
        out.write_record(None::<&[u8]>).ok()?;
        for row in 0..self.rows {
            for (column, width) in self.columns.iter().zip(&widths) {
                let cells = &column.cells[row];
                for at in 0..*width {
                    out.write_field(cells.get(at).map(|cell| safe(cell)).unwrap_or_default())
                        .ok()?;
                }
            }
            out.write_record(None::<&[u8]>).ok()?;
        }
        String::from_utf8(out.into_inner().ok()?).ok()
    }
}

fn moment(at: i64) -> String {
    let second = at.rem_euclid(dates::DAY);
    let (hour, minute) = (second / 3600, second % 3600 / 60);
    format!("{} {hour:02}:{minute:02}", dates::date_text(at))
}

fn link(kind: &str) -> &'static str {
    match kind {
        "blocks" => "Outward issue link (Blocks)",
        "duplicates" => "Outward issue link (Duplicate)",
        "clones" => "Outward issue link (Cloners)",
        _ => "Outward issue link (Relates)",
    }
}

fn seconds(minutes: Option<i32>) -> String {
    let seconds = minutes.map(|minutes| i64::from(minutes) * 60);
    seconds.map(|all| all.to_string()).unwrap_or_default()
}

fn is_person(kind: &str) -> bool {
    kind == "user" || kind == "people"
}

fn words(value: &Value) -> Vec<String> {
    match value {
        Value::Array(all) => all.iter().flat_map(words).collect(),
        Value::String(text) => vec![text.clone()],
        Value::Null => Vec::new(),
        other => vec![other.to_string()],
    }
}

struct Whole<'a> {
    rows: &'a [IssueRow],
    lookup: &'a Lookup,
    cores: HashMap<i64, Core>,
    comments: Vec<Comment>,
    work: Vec<Work>,
    names: Names,
}

impl Whole<'_> {
    fn person(&self, id: Option<&str>) -> String {
        self.names.of(id).unwrap_or_default().replace(';', " ")
    }

    fn head(&self, sheet: &mut Sheet) {
        for (at, row) in self.rows.iter().enumerate() {
            let core = self.cores.get(&row.id);
            let resolved = core.and_then(|core| core.resolved).map(moment);
            let ended = core.and_then(|core| core.resolution.clone());
            sheet.put("Summary", at, &row.summary);
            sheet.put("Issue key", at, &row.key);
            sheet.put("Issue id", at, row.id.to_string());
            sheet.put("Issue Type", at, self.lookup.kind(row.type_id));
            sheet.put("Status", at, self.lookup.status(row.status_id));
            sheet.put("Project key", at, &row.project_key);
            sheet.put("Priority", at, priority(row.priority));
            sheet.put("Resolution", at, ended.unwrap_or_default());
            sheet.put("Assignee", at, self.person(row.assignee_id.as_deref()));
            sheet.put("Reporter", at, self.person(row.reporter_id.as_deref()));
            sheet.put("Created", at, moment(row.created_at));
            sheet.put("Updated", at, moment(row.updated_at));
            sheet.put("Resolved", at, resolved.unwrap_or_default());
            sheet.put("Start date", at, row.start_date.clone().unwrap_or_default());
            sheet.put("Due date", at, row.due_date.clone().unwrap_or_default());
            let points = row.points.map(|points| points.to_string());
            let title = "Custom field (Story Points)";
            sheet.put(title, at, points.unwrap_or_default());
            sheet.put("Parent", at, row.parent_key.clone().unwrap_or_default());
            sheet.put("Team", at, row.team_name.clone().unwrap_or_default());
        }
    }

    fn rest(&self, sheet: &mut Sheet) {
        for (at, row) in self.rows.iter().enumerate() {
            let Some(core) = self.cores.get(&row.id) else {
                continue;
            };
            sheet.put("Original estimate", at, seconds(core.original));
            sheet.put("Remaining Estimate", at, seconds(core.remaining));
            sheet.put("Sprint", at, core.sprint.clone().unwrap_or_default());
            let several = [
                ("Labels", &row.labels),
                ("Components", &core.components),
                ("Fix versions", &core.versions),
                ("Affects versions", &core.affected),
            ];
            for (title, names) in several {
                for name in names {
                    sheet.put(title, at, name);
                }
            }
            let text = core.description.as_ref().map(markup::of);
            sheet.put("Description", at, text.unwrap_or_default());
            for (kind, key) in &core.links {
                sheet.put(link(kind), at, key);
            }
            for (name, kind, value) in &core.own {
                for word in words(value) {
                    let is_person = is_person(kind);
                    let word = if is_person {
                        self.person(Some(&word))
                    } else {
                        word
                    };
                    sheet.put(&format!("Custom field ({name})"), at, word);
                }
            }
        }
    }

    fn told(&self, sheet: &mut Sheet) {
        let places: HashMap<i64, usize> = self
            .rows
            .iter()
            .enumerate()
            .map(|(at, row)| (row.id, at))
            .collect();
        for one in &self.work {
            let who = self.person(Some(&one.person));
            let seconds = i64::from(one.minutes) * 60;
            let cell = format!("{};{};{who};{seconds}", one.note, one.day);
            sheet.put("Log Work", places[&one.issue], cell);
        }
        for one in &self.comments {
            let who = self.person(Some(&one.author));
            let cell = format!("{};{who};{}", moment(one.at), markup::of(&one.body));
            sheet.put("Comment", places[&one.issue], cell);
        }
    }
}

pub fn csv(rows: &[IssueRow], lookup: &Lookup) -> Result<Option<String>> {
    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    let cores = pieces::cores(&ids)?;
    let (comments, work) = (pieces::comments(&ids)?, pieces::work(&ids)?);
    let own = cores.values().flat_map(|core| &core.own);
    let own = own.filter(|(_, kind, _)| is_person(kind));
    let people = rows
        .iter()
        .flat_map(|row| [&row.assignee_id, &row.reporter_id])
        .filter_map(Clone::clone)
        .chain(own.flat_map(|(_, _, value)| words(value)))
        .chain(comments.iter().map(|one| one.author.clone()))
        .chain(work.iter().map(|one| one.person.clone()));
    let whole = Whole {
        names: Names::load(people)?,
        rows,
        lookup,
        cores,
        comments,
        work,
    };
    let mut sheet = Sheet {
        rows: rows.len(),
        columns: Vec::new(),
        places: HashMap::new(),
    };
    whole.head(&mut sheet);
    whole.rest(&mut sheet);
    whole.told(&mut sheet);
    Ok(sheet.written())
}
