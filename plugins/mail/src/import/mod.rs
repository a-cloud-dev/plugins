mod carry;
mod cut;
mod hints;
mod moments;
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
pub const FULL: &str = "full";
pub const WANTING: &str = "wanting";
const LONGEST_NAME: usize = 200;

#[data]
pub struct Start {
    pub name: String,
    pub size: i64,
    pub last: bool,
    pub inbox: bool,
    pub label: bool,
}

#[data]
pub struct Piece {
    pub start: i64,
    pub last: bool,
}

#[data]
pub struct Started {
    pub id: Id,
}

#[data]
pub struct ImportRow {
    pub id: Id,
    pub name: String,
    pub state: String,
    pub size: i64,
    pub before: i64,
    pub part: u8,
    pub last: bool,
    pub added: i64,
    pub known: i64,
    pub broken: i64,
    pub made_at: Timestamp,
}

fn part(row: &Import) -> u8 {
    let whole = row.size.max(1);
    let done = row.before.saturating_add(row.place).clamp(0, whole);
    u8::try_from(done.saturating_mul(100) / whole).unwrap_or(100)
}

pub fn all(person: &str) -> Result<Vec<ImportRow>> {
    let rows = Import::query()
        .filter(Import::PERSON.eq(person.to_owned()))
        .order_by_desc("id")
        .all()?;
    let shown = rows.into_iter().take(50).map(|row| ImportRow {
        id: row.id,
        part: part(&row),
        size: row.size,
        before: row.before,
        last: row.last,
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

fn sent(files: &[Blob]) -> Result<&Blob> {
    let file = files
        .first()
        .ok_or_else(|| refuse("Choose a file with mail.", "Wähle eine Datei mit E-Mails."))?;
    file.keep()?;
    Ok(file)
}

pub fn start(person: &str, files: &[Blob], wanted: &Start) -> Result<Started> {
    let file = sent(files)?;
    let now = Timestamp::now();
    let made = Import::insert(NewImport {
        person: person.to_owned(),
        name: crate::mime::clean(&wanted.name, LONGEST_NAME),
        blob: file.id.clone(),
        size: wanted.size,
        before: 0,
        place: 0,
        last: wanted.last,
        inbox: wanted.inbox,
        label: wanted.label,
        state: RUNNING.to_owned(),
        added: 0,
        known: 0,
        broken: 0,
        made_at: now,
        moved_at: now,
    })?;
    run(made.id)?;
    Ok(Started { id: made.id })
}

pub fn go_on(person: &str, id: Id, files: &[Blob], piece: &Piece) -> Result<()> {
    let row = held(person, id)?;
    if row.state != WANTING || row.before != piece.start {
        return Err(Error::conflict("another part of the file is wanted"));
    }
    let file = sent(files)?;
    Import {
        blob: file.id.clone(),
        place: 0,
        last: piece.last,
        state: RUNNING.to_owned(),
        moved_at: Timestamp::now(),
        ..row
    }
    .update()?;
    run(id)
}

fn held(person: &str, id: Id) -> Result<Import> {
    let found = Import::find(id)?;
    let own = found.filter(|row| row.person == person);
    own.ok_or_else(Error::not_found)
}

pub fn again(person: &str, id: Id) -> Result<()> {
    let row = held(person, id)?;
    if ![STOPPED, FULL].contains(&row.state.as_str()) {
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
    if ![DONE, WANTING].contains(&row.state.as_str()) {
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
