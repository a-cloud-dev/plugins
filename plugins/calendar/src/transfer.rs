use std::collections::HashMap;

use acloud::Timestamp;
use acloud::blobs::{self, Blob};
use acloud::pages;
use acloud::prelude::*;

use crate::answers;
use crate::archive::{self, File};
use crate::calendars;
use crate::ical;
use crate::provider::{self, AT_ONCE, Calendar, Role};
use crate::work::jobs;

const KEPT_SECONDS: i64 = 86_400;
const LARGEST_IMPORT: u64 = 16 * 1024 * 1024;

#[acloud::data]
pub struct Text {
    pub text: String,
}

#[acloud::data]
#[derive(Default)]
pub struct Imported {
    pub added: usize,
    pub updated: usize,
    pub skipped: usize,
}

pub fn text() -> Result<String> {
    let sent = pages::files();
    let Some(file) = sent.first() else {
        return Err(Error::invalid("choose a file"));
    };
    if file.size > LARGEST_IMPORT {
        return Err(Error::invalid("the file is too large"));
    }
    Ok(String::from_utf8_lossy(&file.bytes()?).into_owned())
}

fn plus(sum: &Imported, done: &Imported) -> Imported {
    Imported {
        added: sum.added + done.added,
        updated: sum.updated + done.updated,
        skipped: sum.skipped + done.skipped,
    }
}

pub fn import(calendar: &str, text: &str) -> Result<Imported> {
    if !calendars::one(calendar)?.can_write() {
        return Err(Error::denied());
    }
    if ical::is_answer(text) {
        let updated = answers::by_hand(text)?;
        return Ok(Imported {
            updated,
            skipped: usize::from(updated == 0),
            ..Imported::default()
        });
    }
    let split = ical::split(text)?;
    let start = Imported {
        skipped: split.skipped,
        ..Imported::default()
    };
    split.objects.chunks(AT_ONCE).try_fold(start, |sum, chunk| {
        Ok(plus(&sum, &provider::take_in(calendar, chunk)?))
    })
}

fn keep(name: &str, kind: &str, bytes: &[u8]) -> Result<Blob> {
    let made = blobs::store(name, kind, bytes)?;
    made.keep()?;
    let gone = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + KEPT_SECONDS);
    jobs::DROP_EXPORT.at(gone).enqueue(&made.id)?;
    Ok(made)
}

fn file_of(found: &Calendar) -> Result<File> {
    let stored = provider::events_of(&found.id)?.into_iter();
    let events: Vec<String> = stored.map(|object| object.data).collect();
    let name = &found.details.name;
    Ok(File {
        name: format!("{}.ics", name.replace(['/', '\\'], "-")),
        text: ical::merge(name, &events),
    })
}

fn told_apart(files: Vec<File>) -> Vec<File> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    files
        .into_iter()
        .map(|file| {
            let count = seen.entry(file.name.to_lowercase()).or_default();
            *count += 1;
            match (*count, file.name.strip_suffix(".ics")) {
                (2.., Some(stem)) => File {
                    name: format!("{stem} ({count}).ics"),
                    ..file
                },
                _ => file,
            }
        })
        .collect()
}

pub fn export(calendar: &str) -> Result<Blob> {
    let found = calendars::one(calendar)?;
    if found.role == Role::Busy {
        return Err(Error::denied());
    }
    let file = file_of(&found)?;
    keep(&file.name, "text/calendar", file.text.as_bytes())
}

pub fn export_all() -> Result<Blob> {
    let files = calendars::held()?
        .iter()
        .filter(|found| found.role == Role::Owner)
        .map(file_of)
        .collect::<Result<Vec<File>>>()?;
    let packed = archive::pack(&told_apart(files))?;
    keep("calendars.zip", "application/zip", &packed)
}
