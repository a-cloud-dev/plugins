use std::collections::BTreeMap;

use acloud::db::save;
use acloud::prelude::*;
use acloud::{ErrorKind, log};

use super::Right;
use crate::finding;
use crate::tables::AddressBook;

fn known(outcome: Result<()>) -> Result<()> {
    match outcome {
        Err(why) if matches!(why.kind(), ErrorKind::Conflict | ErrorKind::NotFound) => Ok(()),
        other => other,
    }
}

pub fn made(book: Id) -> Result<()> {
    save()?;
    known(AddressBook::item(book).register())
}

pub fn gone(book: Id) -> Result<()> {
    known(AddressBook::item(book).unregister())?;
    AddressBook::delete(book)?;
    save()
}

pub fn mend(own: impl Iterator<Item = Id>, held: &BTreeMap<Id, Right>) -> Result<()> {
    for book in own.filter(|book| !held.contains_key(book)) {
        match AddressBook::item(book).register() {
            Ok(()) => finding::refresh_book(book)?,
            Err(why) if why.kind() == ErrorKind::Conflict => {}
            Err(why) => log::warn!("an address book waits for its rights: {why}"),
        }
    }
    Ok(())
}
