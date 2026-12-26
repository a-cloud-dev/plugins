use std::collections::HashSet;

use gridcraft_xlsx::{CsvOptions, IoError, decode_text, read_csv, write_csv_with_min_columns};

use gridcraft_engine::core::CellRef;
use gridcraft_engine::model::{Sheet, Workbook};
use serde_json::Value as Json;

use crate::language::Language;

const MARK: &[u8] = &[0xef, 0xbb, 0xbf];
const HIGH: &str = "€\u{81}‚ƒ„…†‡ˆ‰Š‹Œ\u{8d}Ž\u{8f}\u{90}‘’“”•–—˜™š›œ\u{9d}žŸ";
const LONGEST_NUMBER: usize = 15;
const SHORTEST_PHONE: usize = 7;

fn said(error: &IoError) -> String {
    error.to_string()
}

fn delimiter_of(name: &str) -> Option<u8> {
    match name.rsplit_once('.')?.1.to_lowercase().as_str() {
        "csv" => Some(0),
        "tsv" => Some(b'\t'),
        _ => None,
    }
}

pub(crate) fn is_plain(name: &str) -> bool {
    delimiter_of(name).is_some()
}

fn western(text: &str) -> Option<Vec<u8>> {
    let byte = |c: char| match u32::from(c) {
        code @ (0..=0x7f | 0xa0..=0xff) => u8::try_from(code).ok(),
        _ => HIGH
            .chars()
            .position(|high| high == c)
            .and_then(|at| u8::try_from(0x80 + at).ok()),
    };
    text.chars().map(byte).collect()
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn decimals(text: &str) -> Option<bool> {
    let body = text.trim_matches(|c: char| {
        c.is_whitespace() || matches!(c, '+' | '-' | '%' | '€' | '(' | ')')
    });
    let point = body.rfind([',', '.'])?;
    let (whole, part) = (body.get(..point)?, body.get(point + 1..)?);
    let comma = body.get(point..)?.starts_with(',');
    let mut groups = whole.split([',', '.']);
    let first = groups.next().is_some_and(digits);
    let grouped = whole.contains([',', '.']);
    let regular = groups.all(|group| group.len() == 3 && digits(group));
    if !first || !regular || !digits(part) {
        return None;
    }
    if grouped && whole.contains(if comma { ',' } else { '.' }) {
        return (part.len() == 3).then_some(!comma);
    }
    (grouped || part.len() != 3).then_some(comma)
}

fn written_the_german_way(sheet: &Sheet, delimiter: u8) -> bool {
    let (mut commas, mut points) = (false, false);
    for (_, cell) in sheet.cells.iter() {
        match cell.value.as_text().and_then(decimals) {
            Some(true) => commas = true,
            Some(false) => points = true,
            None => {}
        }
    }
    match delimiter {
        b';' => commas || !points,
        _ => commas && !points,
    }
}

fn is_a_name(text: &str, language: Language) -> bool {
    let body = text.trim();
    if let Some(phone) = body.strip_prefix('+') {
        return phone.len() >= SHORTEST_PHONE && digits(phone);
    }
    if digits(body) {
        return body.len() > LONGEST_NUMBER || body.len() > 1 && body.starts_with('0');
    }
    let pair = body.split_once(['/', '-']);
    if pair.is_some_and(|(first, second)| digits(first) && digits(second)) {
        return true;
    }
    language == Language::German && decimals(body) == Some(false)
}

pub(crate) struct Plain {
    pub(crate) language: Language,
    delimiter: u8,
    columns: u32,
    head: String,
    mark: bool,
    western: bool,
    short_ends: bool,
    open_end: bool,
    raw: Workbook,
}

impl Plain {
    pub fn read(name: &str, bytes: &[u8]) -> Result<Option<Self>, String> {
        match delimiter_of(name) {
            Some(delimiter) => Self::split(bytes, delimiter),
            None => Ok(None),
        }
    }

    pub fn pasted(params: &mut Json) -> Result<(), String> {
        let Some(text) = params["text"]
            .as_str()
            .filter(|text| !text.starts_with(['[', '{']))
        else {
            return Ok(());
        };
        let wanted = params["delimiter"]
            .as_str()
            .and_then(|text| text.bytes().next());
        if let Some(plain) = Self::split(text.as_bytes(), wanted.unwrap_or(0))? {
            let delimiter = char::from(plain.delimiter).to_string();
            let sheet = plain.raw.sheet(0).filter(|sheet| !sheet.cells.is_empty());
            let Some(sheet) = sheet else { return Ok(()) };
            let given = plain.translated(sheet)?;
            params["text"] = Json::from(String::from_utf8_lossy(&given).into_owned());
            params["delimiter"] = Json::from(delimiter);
        }
        Ok(())
    }

    fn split(bytes: &[u8], delimiter: u8) -> Result<Option<Self>, String> {
        let text = decode_text(bytes);
        let options = CsvOptions {
            delimiter,
            parse_values: false,
            ..CsvOptions::default()
        };
        let raw = read_csv(bytes, &options).map_err(|error| said(&error))?;
        let Some(sheet) = raw.sheet(0) else {
            return Ok(None);
        };
        let head = text
            .split_inclusive('\n')
            .next()
            .filter(|line| delimiter == 0 && line.to_lowercase().starts_with("sep="));
        let named = head.and_then(|line| line.as_bytes().get(4)).copied();
        let delimiter = named
            .filter(|byte| !byte.is_ascii_control())
            .or(raw.csv_delimiter)
            .unwrap_or(b',');
        let german = written_the_german_way(sheet, delimiter);
        Ok(Some(Self {
            language: if german {
                Language::German
            } else {
                Language::English
            },
            delimiter,
            columns: sheet.csv_min_columns,
            head: head.unwrap_or_default().to_string(),
            mark: bytes.starts_with(MARK),
            western: std::str::from_utf8(bytes).is_err()
                && western(&text).is_some_and(|known| known == bytes),
            short_ends: text.contains('\n') && !text.contains("\r\n"),
            open_end: !text.ends_with(['\n', '\r']),
            raw,
        }))
    }

    pub fn exported(language: Language, name: &str) -> Self {
        let delimiter = match (delimiter_of(name), language) {
            (Some(b'\t'), _) => b'\t',
            (_, Language::German) => b';',
            _ => b',',
        };
        Self {
            language,
            delimiter,
            columns: 0,
            head: String::new(),
            mark: true,
            western: false,
            short_ends: false,
            open_end: false,
            raw: Workbook::new(),
        }
    }

    pub fn fields(&self) -> impl Iterator<Item = (CellRef, &str)> {
        let cells = self
            .raw
            .sheet(0)
            .into_iter()
            .flat_map(|sheet| sheet.cells.iter());
        cells.filter_map(|(at, cell)| Some((at, cell.value.as_text()?)))
    }

    pub fn names(&self) -> impl Iterator<Item = (CellRef, &str)> {
        let columns = self.columns_of_names();
        self.fields().filter(move |(at, text)| {
            is_a_name(text, self.language) || columns.contains(&at.col) && digits(text.trim())
        })
    }

    fn columns_of_names(&self) -> HashSet<u32> {
        let (mut named, mut counted) = (HashSet::new(), HashSet::new());
        for (at, text) in self.fields() {
            if decimals(text).is_some() {
                counted.insert(at.col);
            } else if is_a_name(text, self.language) {
                named.insert(at.col);
            }
        }
        named.retain(|column| !counted.contains(column));
        named
    }

    pub fn settle(&mut self, columns: u32) {
        self.columns = columns;
        self.raw = Workbook::new();
    }

    fn translated(&self, sheet: &Sheet) -> Result<Vec<u8>, String> {
        let field = |at| {
            let value = sheet.value(at);
            self.language.field(value.as_text().unwrap_or_default())
        };
        write_csv_with_min_columns(sheet, self.delimiter, self.columns, field)
            .map_err(|error| said(&error))
    }

    fn line(&self) -> String {
        format!("sep={}\r\n", char::from(self.delimiter))
    }

    pub fn for_the_engine(&self) -> Result<Vec<u8>, String> {
        let Some(sheet) = self.raw.sheet(0) else {
            return Ok(Vec::new());
        };
        let written = self.translated(sheet)?;
        let line = self.line();
        if self.delimiter == b'\t' || written.starts_with(line.as_bytes()) {
            return Ok(written);
        }
        Ok([line.as_bytes(), &written].concat())
    }

    pub fn write(
        &self,
        sheet: &Sheet,
        field: impl FnMut(CellRef) -> String,
    ) -> Result<Vec<u8>, String> {
        let written = write_csv_with_min_columns(sheet, self.delimiter, self.columns, field)
            .map_err(|error| said(&error))?;
        let mut text = String::from_utf8(written).map_err(|error| error.to_string())?;
        if !self.head.is_empty() && text.starts_with(&self.line()) {
            text.drain(..self.line().len());
        }
        if self.short_ends {
            text = text.replace("\r\n", "\n");
        }
        if self.open_end {
            text.truncate(text.trim_end_matches(['\r', '\n']).len());
        }
        text.insert_str(0, &self.head);
        let known = self.western.then(|| western(&text)).flatten();
        Ok(known.unwrap_or_else(|| {
            let mark = if self.mark || self.western { MARK } else { &[] };
            [mark, text.as_bytes()].concat()
        }))
    }
}
