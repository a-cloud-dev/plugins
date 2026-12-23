use std::collections::HashMap;

use acloud::Error;
use acloud::prelude::*;

use super::foreign;
use crate::{dates, fail};

pub const MAX_BYTES: usize = 4 * 1_048_576;
const MAX_ROWS: usize = 5000;
const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

const OTHER_NAMES: [(&str, &str); 30] = [
    ("issue type", "type"),
    ("issue key", "key"),
    ("issue id", "id"),
    ("task id", "id"),
    ("card id", "id"),
    ("due date", "due"),
    ("story points", "points"),
    ("story point estimate", "points"),
    ("custom field (story points)", "points"),
    ("custom field (story point estimate)", "points"),
    ("parent id", "parent"),
    ("parent key", "parent"),
    ("epic link", "parent"),
    ("custom field (epic link)", "parent"),
    ("custom field (parent link)", "parent"),
    ("label", "labels"),
    ("start date", "start"),
    ("custom field (start date)", "start"),
    ("state", "status"),
    ("section/column", "status"),
    ("list name", "status"),
    ("notes", "description"),
    ("card description", "description"),
    ("tags", "labels"),
    ("estimate", "points"),
    ("weight", "points"),
    ("assignee username", "assignee"),
    ("parent issue", "parent"),
    ("parent task", "parent name"),
    ("completed at", "completed"),
];
const FOREIGN_SUMMARIES: [&str; 3] = ["title", "card name", "name"];

pub struct Sheet {
    columns: HashMap<String, Vec<usize>>,
    pub rows: Vec<csv::StringRecord>,
    pub is_foreign: bool,
    pub first_line: u64,
}

fn broken() -> Error {
    fail::invalid(
        "This is not a readable CSV file.",
        "Das ist keine lesbare CSV-Datei.",
    )
}

pub fn too_large() -> Error {
    fail::invalid(
        "The file is larger than 4 MiB.",
        "Die Datei ist größer als 4 MiB.",
    )
}

fn column(title: &str) -> String {
    let title = title.trim().to_lowercase();
    OTHER_NAMES
        .iter()
        .find(|(other, _)| *other == title)
        .map_or(title, |(_, own)| (*own).to_owned())
}

fn separator(text: &str) -> u8 {
    let first = text.lines().next().unwrap_or_default();
    match first.matches(';').count() > first.matches(',').count() {
        true => b';',
        false => b',',
    }
}

fn unguarded(cell: &str) -> &str {
    match cell.strip_prefix('\'') {
        Some(rest) if rest.starts_with(['=', '+', '-', '@']) => rest,
        _ => cell,
    }
}

impl Sheet {
    pub fn parse(text: &str) -> Result<Self> {
        if text.len() > MAX_BYTES {
            return Err(too_large());
        }
        let text = text.trim_start_matches('\u{feff}');
        if text.trim_start().starts_with(['{', '[']) {
            let table = foreign::read(text)?;
            let rows = table.rows.into_iter().map(csv::StringRecord::from);
            let titles = table.titles.iter().map(String::as_str);
            return Self::of(titles, rows.collect(), 1);
        }
        let mut reader = csv::ReaderBuilder::new()
            .flexible(true)
            .delimiter(separator(text))
            .from_reader(text.as_bytes());
        let titles = reader.headers().map_err(|_| broken())?.clone();
        let rows: std::result::Result<Vec<_>, _> = reader.records().take(MAX_ROWS + 1).collect();
        Self::of(titles.iter(), rows.map_err(|_| broken())?, 2)
    }

    fn of<'a>(
        titles: impl Iterator<Item = &'a str>,
        rows: Vec<csv::StringRecord>,
        first_line: u64,
    ) -> Result<Self> {
        let mut columns: HashMap<String, Vec<usize>> = HashMap::new();
        for (at, title) in titles.enumerate() {
            columns.entry(column(title)).or_default().push(at);
        }
        let mut is_foreign = false;
        if !columns.contains_key("summary") {
            let held = FOREIGN_SUMMARIES
                .iter()
                .find_map(|name| columns.remove(*name));
            let held = held.ok_or_else(|| {
                fail::invalid(
                    "A Summary column is required.",
                    "Eine Spalte Summary ist nötig.",
                )
            })?;
            columns.insert("summary".to_owned(), held);
            is_foreign = true;
        }
        if rows.len() > MAX_ROWS {
            return Err(fail::invalid(
                "Only 5,000 rows are imported at once.",
                "Es werden nur 5.000 Zeilen auf einmal importiert.",
            ));
        }
        Ok(Self {
            columns,
            rows,
            is_foreign,
            first_line,
        })
    }

    pub fn line(&self, row: usize) -> u64 {
        row as u64 + self.first_line
    }

    pub fn labels(&self, row: usize) -> Vec<String> {
        let cells = self.all(row, "labels");
        if !self.is_foreign {
            let words = cells.flat_map(|cell| cell.split([' ', ',']));
            return words
                .filter(|word| !word.is_empty())
                .map(str::to_owned)
                .collect();
        }
        let joined = |name: &str| {
            let words: Vec<&str> = name.split_whitespace().collect();
            words.join("-").chars().take(40).collect::<String>()
        };
        let names = cells.flat_map(|cell| cell.split(',')).map(joined);
        names.filter(|name| !name.is_empty()).take(20).collect()
    }

    pub fn all<'a>(&'a self, row: usize, name: &str) -> impl Iterator<Item = &'a str> {
        let record = &self.rows[row];
        let places = self.columns.get(name).map_or(&[][..], Vec::as_slice);
        places
            .iter()
            .filter_map(|&at| record.get(at))
            .map(|cell| unguarded(cell.trim()))
            .filter(|cell| !cell.is_empty())
    }

    pub fn read<'a>(&'a self, row: usize, name: &str) -> &'a str {
        self.all(row, name).next().unwrap_or_default()
    }
}

pub fn date(text: &str) -> Result<String> {
    let day = text.split([' ', 'T']).next().unwrap_or_default();
    let parts: Vec<&str> = day.split('/').collect();
    let [date, month, year] = parts[..] else {
        return dates::checked_date(day);
    };
    let month = MONTHS
        .iter()
        .position(|name| month.eq_ignore_ascii_case(name))
        .map_or(0, |at| at + 1);
    let century = if year.len() == 2 { "20" } else { "" };
    dates::checked_date(&format!("{century}{year}-{month:02}-{date:0>2}"))
}
