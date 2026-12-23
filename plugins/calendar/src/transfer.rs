use std::collections::HashMap;

use acloud::Timestamp;
use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use crate::calendars;
use crate::ical::{self, Entry};
use crate::provider::{self, AT_ONCE, Batch, Key, Role, Stored};
use crate::work::jobs;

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

fn present(calendar: &str, entries: &[Entry]) -> Result<HashMap<String, Stored>> {
    let wanted: Vec<Key> = entries
        .iter()
        .map(|entry| Key::new(calendar, &entry.uid))
        .collect();
    let found = provider::get(&wanted)?.into_iter();
    Ok(found
        .map(|object| (object.key.uid.clone(), object))
        .collect())
}

fn put(batch: Batch, calendar: &str, entry: &Entry, old: Option<&Stored>) -> Batch {
    match old {
        Some(object) => batch.replace(object, entry.data.clone()),
        None => batch.add(calendar, &entry.uid, entry.data.clone()),
    }
}

fn one_by_one(calendar: &str, entries: &[Entry], old: &HashMap<String, Stored>) -> Imported {
    entries.iter().fold(Imported::default(), |done, entry| {
        let known = old.get(&entry.uid);
        match put(Batch::new().quietly(), calendar, entry, known).apply() {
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

fn save(calendar: &str, entries: &[Entry], old: &HashMap<String, Stored>) -> Imported {
    if entries.is_empty() {
        return Imported::default();
    }
    let batch = entries.iter().fold(Batch::new().quietly(), |batch, entry| {
        put(batch, calendar, entry, old.get(&entry.uid))
    });
    let updated = entries
        .iter()
        .filter(|entry| old.contains_key(&entry.uid))
        .count();
    match batch.apply() {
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
    if found.role == Role::Busy {
        return Err(Error::denied());
    }
    let stored = provider::events_of(calendar)?.into_iter();
    let events: Vec<String> = stored.map(|object| object.data).collect();
    let name = format!("{}.ics", found.details.name.replace(['/', '\\'], "-"));
    let text = ical::merge(&found.details.name, &events);
    let made = blobs::store(&name, "text/calendar", text.as_bytes())?;
    made.keep()?;
    let gone = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + KEPT_SECONDS);
    jobs::DROP_EXPORT.at(gone).enqueue(&made.id)?;
    Ok(made)
}
