use std::collections::HashMap;

use acloud::Timestamp;
use acloud::blobs::{self, Blob};
use acloud::collections::{self, Batch, Key, Object};
use acloud::prelude::*;

use crate::calendars;
use crate::ical::{self, Entry};
use crate::work::jobs;

const AT_ONCE: usize = 200;
const PAGE: u32 = 200;
const KEPT_SECONDS: i64 = 86_400;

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

fn present(calendar: &str, entries: &[Entry]) -> Result<HashMap<String, Object>> {
    let mut wanted: Vec<Key> = entries
        .iter()
        .map(|entry| Key::new(calendar, &entry.uid))
        .collect();
    let mut found = HashMap::new();
    while !wanted.is_empty() {
        let page = collections::get(&wanted)?;
        found.extend(
            page.items
                .into_iter()
                .map(|object| (object.key.uid.clone(), object)),
        );
        wanted = page.rest;
    }
    Ok(found)
}

fn put(batch: Batch, calendar: &str, entry: &Entry, old: Option<&Object>) -> Batch {
    match old {
        Some(object) => batch.replace(object, entry.data.clone()),
        None => batch.add(calendar, &entry.uid, entry.data.clone()),
    }
}

fn one_by_one(calendar: &str, entries: &[Entry], old: &HashMap<String, Object>) -> Imported {
    entries.iter().fold(Imported::default(), |done, entry| {
        let known = old.get(&entry.uid);
        match put(Batch::new(), calendar, entry, known).quietly().apply() {
            Ok(_) if known.is_some() => Imported {
                updated: done.updated + 1,
                ..done
            },
            Ok(_) => Imported {
                added: done.added + 1,
                ..done
            },
            Err(_) => Imported {
                skipped: done.skipped + 1,
                ..done
            },
        }
    })
}

fn plus(sum: &Imported, done: &Imported) -> Imported {
    Imported {
        added: sum.added + done.added,
        updated: sum.updated + done.updated,
        skipped: sum.skipped + done.skipped,
    }
}

fn save(calendar: &str, entries: &[Entry], old: &HashMap<String, Object>) -> Imported {
    if entries.is_empty() {
        return Imported::default();
    }
    let batch = entries.iter().fold(Batch::new(), |batch, entry| {
        put(batch, calendar, entry, old.get(&entry.uid))
    });
    let updated = entries
        .iter()
        .filter(|entry| old.contains_key(&entry.uid))
        .count();
    match batch.quietly().apply() {
        Ok(_) => Imported {
            added: entries.len() - updated,
            updated,
            skipped: 0,
        },
        Err(_) => one_by_one(calendar, entries, old),
    }
}

fn take(calendar: &str, entries: &[Entry]) -> Result<Imported> {
    let old = present(calendar, entries)?;
    let (known, new): (Vec<Entry>, Vec<Entry>) = entries
        .iter()
        .cloned()
        .partition(|entry| old.contains_key(&entry.uid));
    Ok(plus(
        &save(calendar, &new, &old),
        &save(calendar, &known, &old),
    ))
}

pub fn import(calendar: &str, text: &str) -> Result<Imported> {
    if !calendars::one(calendar)?.role.can_write() {
        return Err(Error::denied());
    }
    let split = ical::split(text)?;
    let start = Imported {
        skipped: split.skipped,
        ..Imported::default()
    };
    split
        .objects
        .chunks(AT_ONCE)
        .try_fold(start, |sum, chunk| Ok(plus(&sum, &take(calendar, chunk)?)))
}

pub fn export(calendar: &str) -> Result<Blob> {
    let found = calendars::one(calendar)?;
    if found.role == collections::Role::Busy {
        return Err(Error::denied());
    }
    let mut events = Vec::new();
    let mut after = None;
    loop {
        let page = collections::objects(calendar, after.as_deref(), PAGE)?;
        events.extend(
            page.items
                .into_iter()
                .filter(|object| object.component == "VEVENT")
                .map(|object| object.data),
        );
        after = page.next;
        if after.is_none() {
            break;
        }
    }
    let name = format!("{}.ics", found.name.replace(['/', '\\'], "-"));
    let text = ical::merge(&found.name, &events);
    let made = blobs::store(&name, "text/calendar", text.as_bytes())?;
    made.keep()?;
    let gone = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + KEPT_SECONDS);
    jobs::DROP_EXPORT.at(gone).enqueue(&made.id)?;
    Ok(made)
}
