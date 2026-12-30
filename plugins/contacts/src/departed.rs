use acloud::db::save;
use acloud::farewell::{Decided, Farewell, GivenTo, Thing, leave_later};
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::{ErrorKind, Subject, log};

use crate::shelf;
use crate::tables::{AddressBook, PrivateSide};
use crate::{finding, prefs, reached};

const BOOK: &str = <AddressBook as Table>::NAME;
const SIDE: &str = <PrivateSide as Table>::NAME;

struct Left<'a> {
    book: Id,
    held: Option<&'a Thing>,
    side: Option<&'a Thing>,
}

impl Left<'_> {
    fn is_shared(&self) -> bool {
        self.held.is_some_and(|held| !held.shares.is_empty())
    }

    fn names(&self, thing: &Thing) -> bool {
        let mut own = [self.held, self.side].into_iter().flatten();
        own.any(|one| std::ptr::eq(one, thing))
    }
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

fn is_waiting(outcome: Result<()>) -> Result<()> {
    match outcome {
        Err(why) if why.kind() == ErrorKind::Conflict => {
            log::warn!("an address book is shared or decided already: {why}");
            Ok(())
        }
        other => other,
    }
}

fn numbers(things: &[Thing], kind: &str) -> Vec<Id> {
    let of_kind = things.iter().filter(|one| one.kind == kind);
    of_kind.filter_map(|one| one.id.parse().ok()).collect()
}

fn all_left<'a>(person: &str, things: &'a [Thing]) -> Result<Vec<Left<'a>>> {
    let find = |kind: &str, id: Id| {
        let id = id.to_string();
        things.iter().find(|one| one.kind == kind && one.id == id)
    };
    let rows = shelf::left_by(person, &numbers(things, BOOK), &numbers(things, SIDE))?;
    let all = rows.into_iter().map(|(book, side)| Left {
        book,
        held: find(BOOK, book),
        side: side.and_then(|side| find(SIDE, side)),
    });
    Ok(all.collect())
}

fn told(heir: &str, book: Id) -> Result<()> {
    let about = Subject::new(BOOK, book);
    Notification::new("received", about, "/books")
        .key(format!("received-{heir}"))
        .send(&[heir.to_owned()])
        .map(drop)
}

fn hand_on(gone: &Farewell, left: &Left, heir: &str) -> Result<bool> {
    if let Some(held) = left.held
        && !is_done(gone.hand_over(held, heir))?
    {
        return Ok(false);
    }
    if let Some(side) = left.side
        && !is_done(gone.hand_over(side, heir))?
    {
        if left.held.is_none() {
            return Ok(false);
        }
        keep_private(gone, left)?;
    }
    shelf::give(left.book, heir)?;
    save()?;
    Ok(true)
}

fn remove(gone: &Farewell, left: &Left) -> Result<()> {
    if let Some(side) = left.side {
        is_done(gone.unregister(side))?;
    }
    let is_nobodys = match left.held {
        _ if left.is_shared() => false,
        Some(held) => is_done(gone.unregister(held))?,
        None => true,
    };
    if is_nobodys {
        shelf::discard(left.book)?;
    } else {
        shelf::forget_private(left.book)?;
        shelf::free(left.book)?;
    }
    save()
}

fn keep_private(gone: &Farewell, left: &Left) -> Result<()> {
    let apart = shelf::part_off(left.book)?;
    save()?;
    if let Some(book) = apart {
        let side = left.side;
        return wait(
            gone,
            &Left {
                book,
                held: None,
                side,
            },
        );
    }
    if let Some(side) = left.side {
        is_done(gone.unregister(side))?;
    }
    shelf::without_side(left.book)
}

fn wait(gone: &Farewell, left: &Left) -> Result<()> {
    if left.is_shared() {
        keep_private(gone, left)?;
        shelf::free(left.book)?;
        return save();
    }
    if left.held.is_some() {
        if let Some(side) = left.side {
            is_done(gone.unregister(side))?;
        }
        shelf::without_side(left.book)?;
    }
    let (name, size) = shelf::said_of(left.book)?;
    let Some(thing) = left.held.or(left.side) else {
        is_waiting(leave_later(&AddressBook::item(left.book), &name, size))?;
        shelf::free(left.book)?;
        return save();
    };
    shelf::free(left.book)?;
    save()?;
    is_waiting(gone.leave(thing, &name, size))
}

pub fn farewell(gone: &Farewell) -> Result<()> {
    let given_to = gone.given_to()?;
    let things = gone.things()?;
    let all = all_left(gone.person(), &things)?;
    let mut given = None;
    for left in &all {
        if !left.is_shared() && shelf::is_empty(left.book)? {
            remove(gone, left)?;
            continue;
        }
        match &given_to {
            GivenTo::Person(heir) if hand_on(gone, left, heir)? => {
                given = Some((heir.as_str(), left.book));
            }
            GivenTo::Nobody => remove(gone, left)?,
            _ => wait(gone, left)?,
        }
    }
    for thing in &things {
        if !all.iter().any(|left| left.names(thing)) {
            is_done(gone.unregister(thing))?;
        }
    }
    prefs::forget(gone.person())?;
    reached::forget(gone.person())?;
    given.map_or(Ok(()), |(heir, book)| told(heir, book))
}

fn book_of(thing: &Decided) -> Result<Option<Id>> {
    let id: Id = thing.id().parse().map_err(|_| Error::not_found())?;
    if thing.kind() == BOOK {
        return Ok(Some(id));
    }
    if thing.kind() != SIDE {
        let message = format!("nothing is known of a {}", thing.kind());
        return Err(Error::internal(message));
    }
    let side = PrivateSide::query()
        .filter(PrivateSide::ID.eq(id))
        .first()?;
    Ok(side.map(|side| side.book))
}

pub fn handed_over(thing: &Decided) -> Result<()> {
    let (Some(book), Some(owner)) = (book_of(thing)?, thing.new_owner()?) else {
        return Ok(());
    };
    shelf::give(book, &owner)?;
    finding::refresh_book(book)
}

pub fn deleted(thing: &Decided) -> Result<()> {
    book_of(thing)?.map_or(Ok(()), shelf::discard)
}
