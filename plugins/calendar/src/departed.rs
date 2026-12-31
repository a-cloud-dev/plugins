use acloud::db::save;
use acloud::farewell::{Farewell, GivenTo, Thing};
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::{ErrorKind, Subject};

use crate::{orphaned, store};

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
                    orphaned::keep(&calendar, held)?;
                }
            }
            (_, Some(held)) if !held.shares.is_empty() => {
                for thing in others.filter(|one| one.shares.is_empty()) {
                    gone.unregister(thing)?;
                }
                orphaned::keep(&calendar, Some(held))?;
            }
            (_, None) => orphaned::keep(&calendar, None)?,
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
