use std::io::Cursor;

use acloud::blobs::Blob;
use acloud::prelude::*;
use calamine::{Data, Reader, open_workbook_auto_from_rs};

use crate::language::refuse;
use crate::text;
use crate::write::MOST_SEATS;

const MOST_BYTES: u64 = 8 * 1024 * 1024;
const MOST_CELL: usize = 500;
const MOST_COLUMNS: usize = 100;
const ZIP: &[u8] = b"PK\x03\x04";
const OLD_EXCEL: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0];

pub type Cells = Vec<Vec<String>>;

fn unreadable() -> Error {
    refuse(
        "This is neither a CSV nor an Excel file with a table in it",
        "Das ist weder eine CSV- noch eine Excel-Datei mit einer Tabelle darin",
    )
}

fn too_long() -> Error {
    refuse(
        "A file may have at most 10,000 rows",
        "Eine Datei darf höchstens 10.000 Zeilen haben",
    )
}

pub fn cells(file: &Blob) -> Result<Cells> {
    if file.size > MOST_BYTES {
        return Err(refuse(
            "The file is larger than 8 MB",
            "Die Datei ist größer als 8 MB",
        ));
    }
    of_bytes(&file.bytes()?)
}

pub fn of_bytes(bytes: &[u8]) -> Result<Cells> {
    let is_workbook = bytes.starts_with(ZIP) || bytes.starts_with(OLD_EXCEL);
    let found = if is_workbook {
        workbook(bytes)?
    } else {
        table(&decoded(bytes))?
    };
    if found.len() > MOST_SEATS + 1 {
        return Err(too_long());
    }
    Ok(found)
}

fn decoded(bytes: &[u8]) -> String {
    if let Some((encoding, _)) = encoding_rs::Encoding::for_bom(bytes) {
        return encoding.decode(bytes).0.into_owned();
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned(),
    }
}

fn delimiter(text: &str) -> u8 {
    let head = text.lines().find(|line| !line.trim().is_empty());
    let head = head.unwrap_or_default();
    let count = |sign: &u8| head.bytes().filter(|byte| byte == sign).count();
    let best = b"\t;,".iter().copied().max_by_key(count);
    best.unwrap_or(b',')
}

fn table(text: &str) -> Result<Cells> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(delimiter(text))
        .from_reader(text.as_bytes());
    let mut found = Cells::new();
    for record in reader.records() {
        let record = record.map_err(|_| unreadable())?;
        let row: Vec<String> = record.iter().take(MOST_COLUMNS).map(short).collect();
        found.push(row);
        if found.len() > MOST_SEATS + 1 {
            return Err(too_long());
        }
    }
    Ok(filled(found))
}

fn short(cell: &str) -> String {
    text::cut(cell, MOST_CELL)
}

fn filled(rows: Cells) -> Cells {
    let has_words = |row: &Vec<String>| row.iter().any(|cell| !cell.is_empty());
    rows.into_iter().filter(has_words).collect()
}

fn workbook(bytes: &[u8]) -> Result<Cells> {
    let mut book = open_workbook_auto_from_rs(Cursor::new(bytes)).map_err(|_| unreadable())?;
    let names = book.sheet_names();
    for name in names {
        let Ok(range) = book.worksheet_range(&name) else {
            continue;
        };
        if range.height() > MOST_SEATS + 1 {
            return Err(too_long());
        }
        let rows = range.rows().map(|row| {
            let cells = row.iter().take(MOST_COLUMNS);
            cells.map(cell).collect()
        });
        let rows = filled(rows.collect());
        if !rows.is_empty() {
            return Ok(rows);
        }
    }
    Err(unreadable())
}

fn cell(data: &Data) -> String {
    match data {
        Data::DateTime(moment) if moment.is_datetime() => {
            let (year, month, day, ..) = moment.to_ymd_hms_milli();
            format!("{year:04}-{month:02}-{day:02}")
        }
        Data::DateTimeIso(text) => text.chars().take(10).collect(),
        Data::Error(_) | Data::Empty => String::new(),
        other => short(&other.to_string()),
    }
}
