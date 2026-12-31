use acloud::db::save;
use acloud::farewell::{Decided, Farewell, GivenTo, Thing};
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::{ErrorKind, Subject};

use crate::{find, orphaned, store};

const CALENDAR: &str = "calendar";

pub fn calendars(gone: &Farewell) -> Result<()> {
    let given_to = gone.given_to()?;
    let things = gone.things()?;
    let mut given = None;
    for calendar in store::owned_by(gone.person())? {
        save()?;
        let id = calendar.id.to_string();
        let of_it = |thing: &&Thing| thing.id == id;
        let held = things.iter().filter(of_it).find(|one| one.kind == CALENDAR);
        let others = things
            .iter()
            .filter(of_it)
            .filter(|one| one.kind != CALENDAR);
        match (&given_to, held) {
            (GivenTo::Person(to), held) => {
                if held.is_none() && !orphaned::manages(&calendar, to)? {
                    orphaned::keep(&calendar, None)?;
                } else if held.map_or(Ok(true), |held| handed(gone, held, to))? {
                    for thing in others {
                        handed(gone, thing, to)?;
                    }
                    store::give_calendar(calendar.id, to)?;
                    given = Some((to.clone(), id));
                } else {
                    keep(gone, &calendar, held, others)?;
                }
            }
            (_, None) => orphaned::keep(&calendar, None)?,
            (given_to, held)
                if *given_to != GivenTo::Nobody
                    || held.is_some_and(|held| !held.shares.is_empty()) =>
            {
                keep(gone, &calendar, held, others)?;
            }
            (_, held) => {
                store::drop_calendar(calendar.id)?;
                save()?;
                for thing in held.into_iter().chain(others) {
                    gone.unregister(thing)?;
                }
            }
        }
    }
    given.map_or(Ok(()), |(to, calendar)| told(&to, &calendar))
}

fn keep<'a>(
    gone: &Farewell,
    calendar: &store::Calendar,
    held: Option<&Thing>,
    others: impl Iterator<Item = &'a Thing>,
) -> Result<()> {
    for thing in others.filter(|one| one.shares.is_empty()) {
        gone.unregister(thing)?;
    }
    let Some(alone) = held.filter(|held| held.shares.is_empty()) else {
        return orphaned::keep(calendar, held);
    };
    store::forget_search(calendar.id)?;
    save()?;
    match gone.leave(alone, &calendar.title, None) {
        Err(why) if why.kind() == ErrorKind::Conflict => {
            acloud::log::warn!("calendar {} is not left: {}", alone.id, why.message());
            Ok(())
        }
        done => done,
    }
}

fn calendar_of(thing: &Decided) -> Result<Id> {
    match thing.kind() {
        CALENDAR => Ok(thing.id().parse()?),
        kind => Err(Error::internal(format!("nothing is known of a {kind}"))),
    }
}

pub fn handed_over(thing: &Decided) -> Result<()> {
    let calendar = calendar_of(thing)?;
    let Some(owner) = thing.new_owner()? else {
        return Ok(());
    };
    let is_new = store::Calendar::find(calendar)?.is_some_and(|found| found.owner != owner);
    if !is_new {
        return Ok(());
    }
    store::taken(calendar)?;
    store::give_calendar(calendar, &owner)?;
    find::queue(calendar)
}

pub fn deleted(thing: &Decided) -> Result<()> {
    store::drop_calendar(calendar_of(thing)?)
}

fn told(person: &str, calendar: &str) -> Result<()> {
    Notification::new(
        "received",
        Subject::new(CALENDAR, calendar.parse::<i64>()?),
        "/",
    )
    .key(format!("received-{person}"))
    .send(&[person.to_owned()])
    .map(drop)
}

fn handed(gone: &Farewell, thing: &Thing, person: &str) -> Result<bool> {
    match gone.hand_over(thing, person) {
        Err(why) if matches!(why.kind(), ErrorKind::Conflict | ErrorKind::Denied) => {
            acloud::log::warn!("{} is not handed over: {}", thing.id, why.message());
            Ok(false)
        }
        done => done.map(|()| true),
    }
}
