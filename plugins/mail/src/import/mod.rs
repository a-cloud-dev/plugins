mod carry;
mod cut;
mod hints;
#[cfg(test)]
mod tests;

pub use carry::{carry, sweep};

use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use crate::jobs::{Carrying, work};
use crate::language::refuse;
use crate::tables::{Import, NewImport};

pub const RUNNING: &str = "running";
pub const DONE: &str = "done";
pub const STOPPED: &str = "stopped";
const MOST_AT_ONCE: usize = 20;
const LONGEST_NAME: usize = 200;

#[data]
pub struct Start {
    pub inbox: bool,
    pub label: bool,
}

#[data]
pub struct ImportRow {
    pub id: Id,
    pub name: String,
    pub state: String,
    pub part: u8,
    pub added: i64,
    pub known: i64,
    pub broken: i64,
    pub made_at: Timestamp,
}

pub fn all(person: &str) -> Result<Vec<ImportRow>> {
    let rows = Import::query()
        .filter(Import::PERSON.eq(person.to_owned()))
        .order_by_desc("id")
        .all()?;
    let shown = rows.into_iter().take(50).map(|row| ImportRow {
        id: row.id,
        part: u8::try_from(row.place * 100 / row.size.max(1)).unwrap_or(100),
        name: row.name,
        state: row.state,
        added: row.added,
        known: row.known,
        broken: row.broken,
        made_at: row.made_at,
    });
    Ok(shown.collect())
}

fn run(id: Id) -> Result<()> {
    work::CARRY.enqueue(&Carrying { import: id.into() })
}

pub fn start(person: &str, files: &[Blob], wanted: &Start) -> Result<()> {
    if files.is_empty() || files.len() > MOST_AT_ONCE {
        return Err(refuse("Choose 1 to 20 files.", "Wähle 1 bis 20 Dateien."));
    }
    for file in files {
        file.keep()?;
        let made = Import::insert(NewImport {
            person: person.to_owned(),
            name: crate::mime::clean(&file.name, LONGEST_NAME),
            blob: file.id.clone(),
            size: i64::try_from(file.size).unwrap_or(i64::MAX),
            place: 0,
            inbox: wanted.inbox,
            label: wanted.label,
            state: RUNNING.to_owned(),
            added: 0,
            known: 0,
            broken: 0,
            made_at: Timestamp::now(),
            moved_at: Timestamp::now(),
        })?;
        run(made.id)?;
    }
    Ok(())
}

fn held(person: &str, id: Id) -> Result<Import> {
    let found = Import::find(id)?;
    let own = found.filter(|row| row.person == person);
    own.ok_or_else(Error::not_found)
}

pub fn again(person: &str, id: Id) -> Result<()> {
    let row = held(person, id)?;
    if row.state != STOPPED {
        return Ok(());
    }
    Import {
        state: RUNNING.to_owned(),
        moved_at: Timestamp::now(),
        ..row
    }
    .update()?;
    run(id)
}

pub fn drop(person: &str, id: Id) -> Result<()> {
    let row = held(person, id)?;
    if row.state != DONE {
        blobs::release(&row.blob)?;
    }
    Import::delete(row.id)?;
    Ok(())
}

pub fn forget(person: &str) -> Result<()> {
    let rows = Import::query()
        .filter(Import::PERSON.eq(person.to_owned()))
        .all()?;
    rows.into_iter().try_for_each(|row| drop(person, row.id))
}
