use std::collections::HashMap;

use acloud::Error;
use acloud::prelude::*;

use crate::{dates, fail};

pub const MAX_BYTES: usize = 4 * 1_048_576;
const MAX_ROWS: usize = 5000;
const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

const OTHER_NAMES: [(&str, &str); 14] = [
    ("issue type", "type"),
    ("issue key", "key"),
    ("issue id", "id"),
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
];

pub struct Sheet {
    columns: HashMap<String, Vec<usize>>,
    pub rows: Vec<csv::StringRecord>,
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
        let mut reader = csv::ReaderBuilder::new()
            .flexible(true)
            .delimiter(separator(text))
            .from_reader(text.as_bytes());
        let mut columns: HashMap<String, Vec<usize>> = HashMap::new();
        for (at, title) in reader.headers().map_err(|_| broken())?.iter().enumerate() {
            columns.entry(column(title)).or_default().push(at);
        }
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
                "Only 5,000 rows are imported at once.",
                "Es werden nur 5.000 Zeilen auf einmal importiert.",
            ));
        }
        Ok(Self { columns, rows })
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
