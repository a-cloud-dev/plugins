use acloud::blobs::{self, Blob};
use acloud::prelude::*;
use sha2::{Digest, Sha256};

use super::survey::{CardSurvey, Survey, TableSurvey};
use super::{decode, mend, table};
use crate::language::refuse;
use crate::tables::Cut;
use crate::vcard::{self, Fields, Node};

const MOST_BYTES: u64 = 25 * 1024 * 1024;
const MOST_WIDE_BYTES: u64 = 8 * 1024 * 1024;
pub const MOST_PEOPLE: usize = 25_000;
pub const AT_ONCE: usize = 100;
const READ_AT_ONCE: u64 = 512 * 1024;

pub enum Source {
    Cards(Vec<String>),
    Table(table::Rows),
}

pub fn is_word(line: &[u8], word: &[u8]) -> bool {
    let line = line.strip_prefix(decode::MARK).unwrap_or(line);
    line.trim_ascii().eq_ignore_ascii_case(word)
}

pub const BEGIN: &[u8] = b"BEGIN:VCARD";
pub const END: &[u8] = b"END:VCARD";

fn closed(mut card: Vec<u8>) -> String {
    card.extend_from_slice(END);
    card.extend_from_slice(b"\r\n");
    mend::card(card)
}

pub fn read_cards(bytes: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    let mut current: Option<Vec<u8>> = None;
    for line in bytes.split(|byte| *byte == b'\n') {
        if is_word(line, BEGIN) {
            found.extend(current.replace(Vec::new()).map(closed));
        }
        if is_word(line, END) {
            found.extend(current.take().map(closed));
        }
        if let Some(card) = current.as_mut() {
            let line = line.strip_prefix(decode::MARK).unwrap_or(line);
            card.extend_from_slice(line.strip_suffix(b"\r").unwrap_or(line));
            card.extend_from_slice(b"\r\n");
        }
    }
    found.extend(current.map(closed));
    found
}

fn table_of(text: &str) -> Result<Source> {
    table::read(text, AT_ONCE + 1)
        .map(Source::Table)
        .ok_or_else(|| {
            refuse(
                "This is neither a vCard file nor a table with names, addresses or numbers",
                "Das ist weder eine vCard-Datei noch eine Tabelle mit Namen, Adressen oder Nummern",
            )
        })
}

impl Source {
    pub fn len(&self) -> usize {
        match self {
            Self::Cards(all) => all.len(),
            Self::Table(all) => all.rows.len(),
        }
    }

    pub fn node(&self, at: usize) -> std::result::Result<(String, Node), &'static str> {
        match self {
            Self::Cards(all) => card(&all[at]),
            Self::Table(all) => row(&table::person(&all.columns, &all.rows[at])),
        }
    }
}

fn mark(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let digits = digest.iter().take(16).map(|byte| format!("{byte:02x}"));
    format!("import-{}", digits.collect::<String>())
}

fn card(text: &str) -> std::result::Result<(String, Node), &'static str> {
    let mut node = vcard::parse(text).map_err(|_| "unreadable")?;
    if !crate::record::is_person(&node) {
        return Err("group");
    }
    vcard::complete(&mut node).map_err(|_| "nameless")?;
    let given = vcard::first_text(&node, "UID");
    let is_usable = !given.trim().is_empty() && given.len() <= 200;
    let uid = if is_usable { given } else { mark(text) };
    if !is_usable {
        vcard::set_uid(&mut node, &uid);
    }
    Ok((uid, node))
}

fn row(fields: &Fields) -> std::result::Result<(String, Node), &'static str> {
    if *fields == Fields::default() {
        return Err("empty");
    }
    let uid = mark(&acloud::serde_json::to_string(fields).unwrap_or_default());
    let node = vcard::new_card(&uid, fields.clone(), Timestamp::now()).map_err(|error| {
        if error.message().contains("name") {
            "nameless"
        } else {
            "invalid"
        }
    })?;
    Ok((uid, node))
}

fn has_cards(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(2000)];
    head.windows(11)
        .any(|word| word.eq_ignore_ascii_case(b"BEGIN:VCARD"))
}

fn read_some(blob: &Blob, from: u64, end: u64) -> Result<Vec<u8>> {
    if from >= end {
        return Ok(Vec::new());
    }
    blob.read(from, u32::try_from((end - from).min(READ_AT_ONCE))?)
}

fn range(blob: &Blob, mut from: u64, end: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    while from < end {
        let read = read_some(blob, from, end)?;
        if read.is_empty() {
            break;
        }
        from += read.len() as u64;
        bytes.extend(read);
    }
    Ok(bytes)
}

fn narrow(blob: &Blob) -> Result<Option<Blob>> {
    let start = read_some(blob, 0, blob.size.min(4))?;
    let is_wide = decode::is_wide(&start);
    let most = if is_wide { MOST_WIDE_BYTES } else { MOST_BYTES };
    if blob.size > most {
        return Err(refuse(
            "The file can have at most 25 MB, or 8 MB in the encoding UTF-16",
            "Die Datei darf höchstens 25 MB haben, in der Kodierung UTF-16 höchstens 8 MB",
        ));
    }
    if !is_wide {
        return Ok(None);
    }
    let text = decode::text(blob.bytes()?);
    blobs::store(&blob.name, "text/plain", text.as_bytes()).map(Some)
}

fn all_of(blob: &Blob, mut survey: impl Survey) -> Result<(Vec<Cut>, usize)> {
    let mut read = 0;
    loop {
        let bytes = read_some(blob, read, blob.size)?;
        if bytes.is_empty() {
            return Ok(survey.finish());
        }
        read += bytes.len() as u64;
        survey.feed(&bytes);
    }
}

pub struct Surveyed {
    pub blob: Blob,
    pub cuts: Vec<Cut>,
    pub count: usize,
}

pub fn survey(blob: &Blob) -> Result<Surveyed> {
    let blob = narrow(blob)?.unwrap_or_else(|| blob.clone());
    let start = read_some(&blob, 0, blob.size)?;
    let (cuts, count) = if has_cards(&start) {
        all_of(&blob, CardSurvey::default())?
    } else {
        all_of(&blob, TableSurvey::new(&start))?
    };
    if count > 0 {
        piece(&blob, &cuts, count, 0)?;
    }
    Ok(Surveyed { blob, cuts, count })
}

pub struct Piece {
    pub source: Source,
    pub first: usize,
    pub until: usize,
}

pub fn piece(blob: &Blob, cuts: &[Cut], total: usize, place: usize) -> Result<Piece> {
    let next = cuts.partition_point(|cut| cut.place <= place);
    let cut = next.checked_sub(1).and_then(|at| cuts.get(at));
    let cut = cut.ok_or_else(|| Error::invalid("start this import again"))?;
    let end = cuts.get(next).map_or(blob.size, |cut| cut.offset as u64);
    let bytes = range(blob, cut.offset as u64, end)?;
    let source = if has_cards(&bytes[..bytes.len().min(20)]) {
        Source::Cards(read_cards(&bytes))
    } else {
        let mut all = range(blob, 0, cuts[0].offset as u64)?;
        all.extend(bytes);
        table_of(&decode::text(all))?
    };
    Ok(Piece {
        source,
        first: cut.place,
        until: cuts.get(next).map_or(total, |cut| cut.place),
    })
}

impl Piece {
    pub fn end(&self) -> usize {
        self.until.min(self.first + self.source.len())
    }
}
