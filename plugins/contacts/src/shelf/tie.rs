use std::collections::BTreeMap;

use acloud::db::save;
use acloud::prelude::*;
use acloud::{ErrorKind, log};

use super::Right;
use crate::finding;
use crate::tables::{AddressBook, NewPrivateSide, PrivateSide};

fn known(outcome: Result<()>) -> Result<()> {
    match outcome {
        Err(why) if matches!(why.kind(), ErrorKind::Conflict | ErrorKind::NotFound) => Ok(()),
        other => other,
    }
}

pub fn made(book: Id) -> Result<()> {
    save()?;
    known(AddressBook::item(book).register())?;
    part(book)
}

fn side(book: Id) -> Result<Option<PrivateSide>> {
    PrivateSide::query()
        .filter(PrivateSide::BOOK.eq(book))
        .first()
}

fn part(book: Id) -> Result<()> {
    let mut side = match side(book)? {
        Some(side) => side,
        None => PrivateSide::insert(NewPrivateSide { book, ready: false })?,
    };
    save()?;
    known(PrivateSide::item(side.id).register())?;
    side.ready = true;
    side.update().map(drop)
}

pub fn gone(book: Id) -> Result<()> {
    let side = side(book)?;
    AddressBook::delete(book)?;
    save()?;
    known(AddressBook::item(book).unregister())?;
    side.map_or(Ok(()), |side| {
        known(PrivateSide::item(side.id).unregister())
    })
}

fn repair(book: Id, is_held: bool) -> Result<()> {
    if !is_held {
        AddressBook::item(book).register()?;
    }
    part(book)
}

pub fn mend(own: impl Iterator<Item = (Id, bool)>, held: &BTreeMap<Id, Right>) -> Result<()> {
    for (book, is_parted) in own {
        let is_held = held.contains_key(&book);
        if is_held && is_parted {
            continue;
        }
        match repair(book, is_held) {
            Ok(()) => finding::refresh_book(book)?,
            Err(why) if why.kind() == ErrorKind::Conflict => {}
            Err(why) => log::warn!("an address book waits for its rights: {why}"),
        }
    }
    Ok(())
}
