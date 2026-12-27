use acloud::blobs::Blob;
use acloud::pages;
use acloud::prelude::*;

use crate::answers;
use crate::calendars;
use crate::ical::{self, Index, Range, Skipped, Split};
use crate::provider::{self, AT_ONCE};

const LARGEST: u64 = 16 * 1024 * 1024;
const LARGEST_ANSWER: u32 = 256 * 1024;
const PART_BYTES: u64 = 400 * 1024;
const PART_ENTRIES: usize = 400;
const LARGEST_PART: u64 = 2 * 1024 * 1024;
const MOST_ZONES: u64 = 512 * 1024;
const PIECE: u32 = 256 * 1024;
const KINDS: [&str; 2] = ["VEVENT", "VTODO"];
const ANSWERS: [&str; 2] = ["REPLY", "COUNTER"];

#[acloud::data]
pub struct Text {
    pub text: String,
}

#[acloud::data]
pub struct From {
    pub from: u64,
}

#[acloud::data]
pub struct Piece {
    pub text: String,
    pub next: Option<u64>,
}

#[acloud::data]
#[derive(Default)]
pub struct Imported {
    pub added: usize,
    pub updated: usize,
    pub skipped: usize,
    pub why: Skipped,
}

impl Imported {
    pub const fn new(added: usize, updated: usize, why: Skipped) -> Self {
        Self {
            added,
            updated,
            skipped: why.total(),
            why,
        }
    }

    const fn plus(&self, other: &Self) -> Self {
        let why = self.why.plus(&other.why);
        Self::new(self.added + other.added, self.updated + other.updated, why)
    }
}

#[acloud::data]
#[derive(Default)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub is_calendar: bool,
    pub done: Imported,
    pub zones: Vec<Range>,
    pub parts: Vec<Vec<Range>>,
}

#[acloud::data]
pub struct Part {
    pub zones: Vec<Range>,
    pub spans: Vec<Range>,
}

fn sent() -> Result<Blob> {
    let mut files = pages::files().into_iter();
    let file = files
        .next()
        .ok_or_else(|| Error::invalid("choose a file"))?;
    if file.size > LARGEST {
        return Err(Error::invalid("the file is too large"));
    }
    Ok(file)
}

fn require_write(calendar: &str) -> Result<()> {
    if calendars::one(calendar)?.can_write() {
        Ok(())
    } else {
        Err(Error::denied())
    }
}

pub fn text(place: &From) -> Result<Piece> {
    let file = sent()?;
    let mut bytes = file.read(place.from, PIECE)?;
    let end = place.from + bytes.len() as u64;
    let is_last = end >= file.size;
    if let Err(torn) = std::str::from_utf8(&bytes)
        && torn.error_len().is_none()
        && !is_last
    {
        bytes.truncate(torn.valid_up_to());
    }
    Ok(Piece {
        next: (!is_last).then_some(place.from + bytes.len() as u64),
        text: String::from_utf8_lossy(&bytes).into_owned(),
    })
}

fn by_answer(text: &str) -> Result<Imported> {
    let updated = answers::by_hand(text)?;
    let broken = usize::from(updated == 0);
    Ok(Imported::new(
        0,
        updated,
        Skipped {
            broken,
            ..Skipped::default()
        },
    ))
}

fn taken(calendar: &str, split: Split) -> Result<Imported> {
    let start = Imported::new(0, 0, split.skipped);
    split.objects.chunks(AT_ONCE).try_fold(start, |sum, chunk| {
        Ok(sum.plus(&provider::take_in(calendar, chunk)?))
    })
}

pub fn import(calendar: &str, text: &str) -> Result<Imported> {
    require_write(calendar)?;
    if ical::is_answer(text) {
        return by_answer(text);
    }
    taken(calendar, ical::readable(text, &KINDS)?)
}

fn parts_of(index: &Index) -> Vec<Vec<Range>> {
    let mut parts = Vec::new();
    let mut at = 0;
    while at < index.len() {
        let count = index.fitting(at, PART_ENTRIES, PART_BYTES);
        parts.push(index.spans(at, count));
        at += count;
    }
    parts
}

pub fn plan(calendar: &str) -> Result<Plan> {
    require_write(calendar)?;
    let file = sent()?;
    let index = Index::of(file.reader(), &KINDS)?;
    if !index.is_calendar {
        return Ok(Plan::default());
    }
    if ANSWERS.contains(&index.method.as_str()) {
        let text = file.read(0, LARGEST_ANSWER)?;
        return Ok(Plan {
            is_calendar: true,
            done: by_answer(&String::from_utf8_lossy(&text))?,
            ..Plan::default()
        });
    }
    let parts = parts_of(&index);
    let mut read = 0;
    let zones = index.zones.into_iter().take_while(|zone| {
        read += zone.length();
        read <= MOST_ZONES
    });
    Ok(Plan {
        is_calendar: true,
        zones: zones.collect(),
        done: Imported::new(0, 0, index.skipped),
        parts,
    })
}

pub fn part(calendar: &str, wanted: &Part) -> Result<Imported> {
    require_write(calendar)?;
    let file = sent()?;
    let all = wanted.zones.iter().chain(&wanted.spans);
    let bytes = all.fold(0_u64, |sum, span| sum.saturating_add(span.length()));
    if bytes > LARGEST_PART {
        return Err(Error::invalid("the part is too large"));
    }
    let text = ical::gathered(&file, &wanted.zones, &wanted.spans)?;
    taken(calendar, ical::readable(&text, &KINDS)?)
}
