use acloud::db::save;
use acloud::farewell::{Farewell, GivenTo, Thing};
use acloud::prelude::*;
use acloud::{ErrorKind, log};

use crate::shelf;
use crate::tables::AddressBook;
use crate::{prefs, reached};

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

fn manager(thing: &Thing) -> Option<&str> {
    thing.shares.iter().find_map(|share| match &share.grantee {
        Grantee::User(person) if share.actions.iter().any(|one| one == "share") => {
            Some(person.as_str())
        }
        _ => None,
    })
}

fn pass_on(gone: &Farewell, thing: &Thing, chosen: Option<&str>) -> Result<()> {
    let book: Id = thing.id.parse()?;
    if let Some(heir) = chosen.or_else(|| manager(thing)) {
        if is_done(gone.hand_over(thing, heir))? {
            shelf::adopt(book, heir)?;
        }
    } else if thing.shares.is_empty() && is_done(gone.unregister(thing))? {
        AddressBook::delete(book)?;
    }
    save()
}

pub fn farewell(gone: &Farewell) -> Result<()> {
    let given_to = gone.given_to()?;
    let chosen = match &given_to {
        GivenTo::Person(person) => Some(person.as_str()),
        _ => None,
    };
    prefs::forget(gone.person())?;
    reached::forget(gone.person())?;
    shelf::orphan(gone.person())?;
    save()?;
    for thing in gone.things()? {
        if thing.kind == <AddressBook as Table>::NAME {
            pass_on(gone, &thing, chosen)?;
        } else {
            is_done(gone.unregister(&thing))?;
        }
    }
    Ok(())
}
