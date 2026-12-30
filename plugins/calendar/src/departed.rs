use acloud::farewell::{Farewell, GivenTo, Thing};
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::sharing::Grantee;
use acloud::{ErrorKind, Subject};

use crate::{orphaned, store};

const CALENDAR: &str = "calendar";

pub fn calendars(gone: &Farewell) -> Result<()> {
    let given_to = gone.given_to()?;
    let things = gone.things()?;
    let mut given = None;
    for calendar in store::owned_by(gone.person())? {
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
                    orphaned::settle(calendar.id)?;
                } else if held.map_or(Ok(true), |held| handed(gone, held, to))? {
                    for thing in others {
                        handed(gone, thing, to)?;
                    }
                    store::give_calendar(calendar.id, to)?;
                    given = Some((to.clone(), id));
                } else {
                    keep(held, calendar.id)?;
                }
            }
            (_, Some(held)) if !held.shares.is_empty() => {
                for thing in others.filter(|one| one.shares.is_empty()) {
                    gone.unregister(thing)?;
                }
                keep(Some(held), calendar.id)?;
            }
            (_, None) => orphaned::settle(calendar.id)?,
            (_, held) => {
                store::drop_calendar(calendar.id)?;
                for thing in held.into_iter().chain(others) {
                    gone.unregister(thing)?;
                }
            }
        }
    }
    given.map_or(Ok(()), |(to, calendar)| told(&to, &calendar))
}

fn keep(held: Option<&Thing>, calendar: Id) -> Result<()> {
    let grantees: Vec<Grantee> = held
        .into_iter()
        .flat_map(|held| held.shares.iter())
        .map(|share| share.grantee.clone())
        .collect();
    store::orphan(calendar, &grantees)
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
