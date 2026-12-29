use acloud::Error;
use acloud::prelude::*;

use super::columns::{self, Columns, Wishes};
use super::days::{Days, Order};
use super::foreign;
use crate::fail;

pub const MAX_BYTES: usize = 4 * 1_048_576;
const MAX_ROWS: usize = 5000;
const EXAMPLE: usize = 60;

pub struct Sheet {
    columns: Columns,
    pub days: Days,
    is_jira: bool,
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

fn is_key(title: &str) -> bool {
    let title = title.trim().to_lowercase();
    title == "issue key" || title == "vorgangsschlüssel"
}

impl Sheet {
    pub fn parse(text: &str, wishes: &Wishes<'_>) -> Result<Self> {
        if text.len() > MAX_BYTES {
            return Err(too_large());
        }
        let text = text.trim_start_matches('\u{feff}');
        if text.trim_start().starts_with(['{', '[']) {
            let table = foreign::read(text)?;
            let rows = table.rows.into_iter().map(csv::StringRecord::from);
            return Self::of(table.titles, rows.collect(), 1, &Wishes::default());
        }
        let mut reader = csv::ReaderBuilder::new()
            .flexible(true)
            .delimiter(separator(text))
            .from_reader(text.as_bytes());
        let titles = reader.headers().map_err(|_| broken())?.clone();
        let rows: std::result::Result<Vec<_>, _> = reader.records().take(MAX_ROWS + 1).collect();
        let titles = titles.iter().map(str::to_owned).collect();
        Self::of(titles, rows.map_err(|_| broken())?, 2, wishes)
    }

    fn of(
        titles: Vec<String>,
        rows: Vec<csv::StringRecord>,
        first_line: u64,
        wishes: &Wishes<'_>,
    ) -> Result<Self> {
        if rows.len() > MAX_ROWS {
            return Err(fail::invalid(
                "Only 5,000 rows are imported at once.",
                "Es werden nur 5.000 Zeilen auf einmal importiert.",
            ));
        }
        Ok(Self {
            columns: columns::read(&titles, wishes)?,
            days: Days::default(),
            is_jira: titles.iter().any(|title| is_key(title)),
            titles,
            rows,
            first_line,
        })
    }

    pub fn dated(mut self, order: Option<Order>) -> Self {
        self.days = Days::of(&self, order);
        self
    }

    pub fn has_titles(&self) -> bool {
        self.columns.places.contains_key("summary")
    }

    pub fn checked(self) -> Result<Self> {
        if !self.has_titles() {
            return Err(fail::invalid(
                "Choose which column is the title.",
                "Wähle, welche Spalte der Titel ist.",
            ));
        }
        if self.days.open.is_some() {
            return Err(fail::invalid(
                "Choose whether the day or the month comes first in the dates.",
                "Wähle, ob in den Daten der Tag oder der Monat zuerst steht.",
            ));
        }
        Ok(self)
    }

    pub fn is_foreign(&self) -> bool {
        self.columns.is_foreign
    }

    pub fn is_jira(&self) -> bool {
        self.is_jira
    }

    pub fn is_lenient(&self) -> bool {
        self.is_foreign() || self.is_jira()
    }

    pub fn field_at(&self, at: usize) -> Option<&'static str> {
        let mut places = self.columns.places.iter();
        let found = places.find(|(_, places)| places.contains(&at));
        found.map(|(field, _)| *field)
    }

    pub fn examples(&self) -> Vec<String> {
        let mut found = vec![String::new(); self.titles.len()];
        for row in &self.rows {
            for (held, cell) in found.iter_mut().zip(row) {
                if held.is_empty() && !cell.is_empty() {
                    let words = cell.split_whitespace().take(EXAMPLE);
                    let line = words.collect::<Vec<_>>().join(" ");
                    *held = line.chars().take(EXAMPLE).collect();
                }
            }
        }
        found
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

    pub fn cells<'a>(&'a self, row: usize, name: &str) -> impl Iterator<Item = (&'a str, &'a str)> {
        let record = &self.rows[row];
        let places = self.columns.places.get(name).map_or(&[][..], Vec::as_slice);
        places
            .iter()
            .filter_map(|&at| Some((self.titles.get(at)?.as_str(), record.get(at)?)))
            .map(|(title, cell)| (title, unguarded(cell.trim())))
            .filter(|(_, cell)| !cell.is_empty())
    }

    pub fn all<'a>(&'a self, row: usize, name: &str) -> impl Iterator<Item = &'a str> {
        self.cells(row, name).map(|(_, cell)| cell)
    }

    pub fn read<'a>(&'a self, row: usize, name: &str) -> &'a str {
        self.all(row, name).next().unwrap_or_default()
    }
}
