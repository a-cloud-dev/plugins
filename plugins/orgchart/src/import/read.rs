use std::collections::BTreeMap;
use std::io::{self, Cursor, Read};

use acloud::blobs::{self, Blob};
use acloud::prelude::*;
use calamine::{Data, DataRef, Reader, Xlsx, open_workbook_from_rs};
use zip::ZipArchive;

use crate::language::refuse;
use crate::text;
use crate::write::{MOST_SEATS, too_much};

const MOST_BYTES: u64 = 8 * 1024 * 1024;
const MOST_TEXT: usize = 2_500_000;
const MOST_CELL: usize = 700;
const MOST_COLUMNS: usize = 100;
const MOST_UNPACKED: u64 = 5 * 1024 * 1024;
const MOST_PARTS: usize = 1_000;
const MOST_WORK: u64 = 6_900_000;
const EACH_CELL: u64 = 60;
const TABLE: &str = "text/x-orgchart-table";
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
        "A file may have at most 6,000 rows",
        "Eine Datei darf höchstens 6.000 Zeilen haben",
    )
}

fn too_large() -> Error {
    refuse(
        "This Excel file is too large. Keep only the sheet with the people, or save it as CSV",
        "Diese Excel-Datei ist zu groß. Lass nur das Blatt mit den Personen darin, oder speichere sie als CSV",
    )
}

pub fn cells(file: &Blob) -> Result<Cells> {
    if file.size > MOST_BYTES {
        return Err(refuse(
            "The file is larger than 8 MB",
            "Die Datei ist größer als 8 MB",
        ));
    }
    if file.media_type == TABLE {
        return table(&decoded(&file.bytes()?), b',');
    }
    of_bytes(&file.bytes()?)
}

pub fn kept(file: &Blob, cells: &Cells) -> Result<Blob> {
    if file.read(0, 4)? != ZIP {
        file.keep()?;
        return Ok(file.clone());
    }
    let mut writer = csv::WriterBuilder::new()
        .flexible(true)
        .from_writer(Vec::new());
    for row in cells {
        writer.write_record(row).map_err(|_| unreadable())?;
    }
    let bytes = writer.into_inner().map_err(|_| unreadable())?;
    let kept = blobs::store(&file.name, TABLE, &bytes)?;
    kept.keep()?;
    Ok(kept)
}

pub fn of_bytes(bytes: &[u8]) -> Result<Cells> {
    if bytes.starts_with(OLD_EXCEL) {
        return Err(refuse(
            "This is an old Excel file. Save it as .xlsx or CSV first",
            "Das ist eine alte Excel-Datei. Speichere sie zuerst als .xlsx oder CSV",
        ));
    }
    let found = if bytes.starts_with(ZIP) {
        workbook(bytes)?
    } else {
        let text = decoded(bytes);
        table(&text, delimiter(&text))?
    };
    if found.len() > MOST_SEATS + 1 {
        return Err(too_long());
    }
    if found.iter().flatten().map(String::len).sum::<usize>() > MOST_TEXT {
        return Err(too_much());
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

fn table(text: &str, delimiter: u8) -> Result<Cells> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(delimiter)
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

fn size_of(bytes: &[u8]) -> Result<u64> {
    let mut parts = ZipArchive::new(Cursor::new(bytes)).map_err(|_| unreadable())?;
    if parts.len() > MOST_PARTS {
        return Err(too_large());
    }
    let mut room = MOST_UNPACKED;
    for at in 0..parts.len() {
        let part = parts.by_index(at).map_err(|_| unreadable())?;
        if part.name().starts_with("xl/media/") {
            continue;
        }
        if part.size() > room {
            return Err(too_large());
        }
        let read = io::copy(&mut part.take(room + 1), &mut io::sink()).map_err(|_| unreadable())?;
        room = room.checked_sub(read).ok_or_else(too_large)?;
    }
    Ok(MOST_UNPACKED - room)
}

fn sheet(book: &mut Xlsx<Cursor<&[u8]>>, name: &str, most: u64) -> Result<Cells> {
    let mut rows: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    let Ok(mut cells) = book.worksheet_cells_reader(name) else {
        return Ok(Cells::new());
    };
    let mut count = 0;
    while let Some(found) = cells.next_cell().map_err(|_| unreadable())? {
        count += 1;
        if count > most {
            return Err(too_large());
        }
        let (row, column) = found.get_position();
        let column = usize::try_from(column)?;
        let words = cell(found.get_value());
        if column >= MOST_COLUMNS || words.is_empty() {
            continue;
        }
        let row = rows.entry(row).or_default();
        if row.len() <= column {
            row.resize(column + 1, String::new());
        }
        row[column] = words;
        if rows.len() > MOST_SEATS + 1 {
            return Err(too_long());
        }
    }
    Ok(rows.into_values().collect())
}

fn workbook(bytes: &[u8]) -> Result<Cells> {
    let most = MOST_WORK.saturating_sub(size_of(bytes)?) / EACH_CELL;
    let mut book: Xlsx<_> = open_workbook_from_rs(Cursor::new(bytes)).map_err(|_| unreadable())?;
    for name in book.sheet_names() {
        let rows = filled(sheet(&mut book, &name, most)?);
        if !rows.is_empty() {
            return Ok(rows);
        }
    }
    Err(unreadable())
}

fn cell(data: &DataRef<'_>) -> String {
    match data {
        DataRef::SharedString(text) => short(text),
        DataRef::String(text) => short(text),
        other => plain(&Data::from(other.clone())),
    }
}

fn plain(data: &Data) -> String {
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
