use acloud::Error;
use acloud::prelude::*;

use super::columns::{self, ColumnChoice, Columns};
use super::foreign;
use crate::{dates, fail};

pub const MAX_BYTES: usize = 4 * 1_048_576;
const MAX_ROWS: usize = 5000;
const EXAMPLE: usize = 60;
const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

pub struct Sheet {
    columns: Columns,
    pub titles: Vec<String>,
    pub rows: Vec<csv::StringRecord>,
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
    pub fn parse(text: &str, choices: &[ColumnChoice]) -> Result<Self> {
        if text.len() > MAX_BYTES {
            return Err(too_large());
        }
        let text = text.trim_start_matches('\u{feff}');
        if text.trim_start().starts_with(['{', '[']) {
            let table = foreign::read(text)?;
            let rows = table.rows.into_iter().map(csv::StringRecord::from);
            return Self::of(table.titles, rows.collect(), 1, &[]);
        }
        let mut reader = csv::ReaderBuilder::new()
            .flexible(true)
            .delimiter(separator(text))
            .from_reader(text.as_bytes());
        let titles = reader.headers().map_err(|_| broken())?.clone();
        let rows: std::result::Result<Vec<_>, _> = reader.records().take(MAX_ROWS + 1).collect();
        let titles = titles.iter().map(str::to_owned).collect();
        Self::of(titles, rows.map_err(|_| broken())?, 2, choices)
    }

    fn of(
        titles: Vec<String>,
        rows: Vec<csv::StringRecord>,
        first_line: u64,
        choices: &[ColumnChoice],
    ) -> Result<Self> {
        if rows.len() > MAX_ROWS {
            return Err(fail::invalid(
                "Only 5,000 rows are imported at once.",
                "Es werden nur 5.000 Zeilen auf einmal importiert.",
            ));
        }
        Ok(Self {
            columns: columns::read(&titles, choices)?,
            titles,
            rows,
            first_line,
        })
    }

    pub fn checked(self) -> Result<Self> {
        if self.columns.places.contains_key("summary") {
            return Ok(self);
        }
        Err(fail::invalid(
            "Choose which column is the summary.",
            "Wähle, welche Spalte die Zusammenfassung ist.",
        ))
    }

    pub fn is_foreign(&self) -> bool {
        self.columns.is_foreign
    }

    pub fn field_at(&self, at: usize) -> Option<&'static str> {
        let mut places = self.columns.places.iter();
        let found = places.find(|(_, places)| places.contains(&at));
        found.map(|(field, _)| *field)
    }

    pub fn example(&self, at: usize) -> String {
        let cells = self.rows.iter().filter_map(|row| row.get(at));
        let first = cells.map(str::trim).find(|cell| !cell.is_empty());
        let words = first.unwrap_or_default().split_whitespace();
        let line = words.take(EXAMPLE).collect::<Vec<_>>().join(" ");
        line.chars().take(EXAMPLE).collect()
    }

    pub fn is_table(&self) -> bool {
        self.first_line > 1
    }

    pub fn line(&self, row: usize) -> u64 {
        row as u64 + self.first_line
    }

    pub fn labels(&self, row: usize) -> Vec<String> {
        let cells = self.all(row, "labels");
        if !self.is_foreign() {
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
        let places = self.columns.places.get(name).map_or(&[][..], Vec::as_slice);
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
