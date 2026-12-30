use acloud::db::save;
use acloud::farewell::{Farewell, GivenTo, Thing};
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::{ErrorKind, Subject, log};

use crate::shelf;
use crate::tables::{AddressBook, PrivateSide};
use crate::{prefs, reached};

struct Left<'a> {
    book: Id,
    held: &'a Thing,
    side: Option<&'a Thing>,
}

fn is_done(outcome: Result<()>) -> Result<bool> {
    match outcome {
        Ok(()) => Ok(true),
        Err(why)
            if matches!(
                why.kind(),
                ErrorKind::Conflict | ErrorKind::Denied | ErrorKind::NotFound
            ) =>
        {
            log::warn!("an address book stays with whoever has it: {why}");
            Ok(false)
        }
        Err(why) => Err(why),
    }
}

fn side_of(book: Id) -> Result<Option<String>> {
    let side = PrivateSide::query()
        .filter(PrivateSide::BOOK.eq(book))
        .first()?;
    Ok(side.map(|side| side.id.to_string()))
}

fn left<'a>(things: &'a [Thing], book: Id) -> Result<Option<Left<'a>>> {
    let find = |kind: &str, id: &str| things.iter().find(|one| one.kind == kind && one.id == id);
    let Some(held) = find(<AddressBook as Table>::NAME, &book.to_string()) else {
        return Ok(None);
    };
    let side = side_of(book)?;
    let side = side.and_then(|id| find(<PrivateSide as Table>::NAME, &id));
    Ok(Some(Left { book, held, side }))
}

fn told(heir: &str, book: Id) -> Result<()> {
    let about = Subject::new(<AddressBook as Table>::NAME, book);
    Notification::new("received", about, "/books")
        .key(format!("received-{heir}"))
        .send(&[heir.to_owned()])
        .map(drop)
}

fn hand_on(gone: &Farewell, left: &Left, heir: &str) -> Result<bool> {
    if !is_done(gone.hand_over(left.held, heir))? {
        return Ok(false);
    }
    if let Some(side) = left.side {
        is_done(gone.hand_over(side, heir))?;
    }
    shelf::give(left.book, heir)?;
    save()?;
    Ok(true)
}

fn remove(gone: &Farewell, left: &Left) -> Result<()> {
    if !is_done(gone.unregister(left.held))? {
        return Ok(());
    }
    if let Some(side) = left.side {
        is_done(gone.unregister(side))?;
    }
    AddressBook::delete(left.book)?;
    save()
}

fn hide(gone: &Farewell, left: &Left) -> Result<()> {
    if let Some(side) = left.side {
        is_done(gone.unregister(side))?;
    }
    Ok(())
}

pub fn farewell(gone: &Farewell) -> Result<()> {
    let given_to = gone.given_to()?;
    let things = gone.things()?;
    let mut given = None;
    for book in shelf::owned_by(gone.person())? {
        let Some(left) = left(&things, book)? else {
            continue;
        };
        match &given_to {
            GivenTo::Person(heir) if hand_on(gone, &left, heir)? => {
                given = Some((heir.as_str(), book));
            }
            GivenTo::Person(_) => hide(gone, &left)?,
            _ if left.held.shares.is_empty() => remove(gone, &left)?,
            _ => hide(gone, &left)?,
        }
    }
    shelf::orphan(gone.person())?;
    prefs::forget(gone.person())?;
    reached::forget(gone.person())?;
    given.map_or(Ok(()), |(heir, book)| told(heir, book))
}
