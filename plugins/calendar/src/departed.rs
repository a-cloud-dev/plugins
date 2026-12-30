use acloud::ErrorKind;
use acloud::farewell::{Farewell, GivenTo, Thing};
use acloud::prelude::*;

use crate::store;

const CALENDAR: &str = "calendar";

pub fn calendars(gone: &Farewell) -> Result<()> {
    let given_to = gone.given_to()?;
    let things = gone.things()?;
    for calendar in things.iter().filter(|thing| thing.kind == CALENDAR) {
        let id: Id = calendar.id.parse()?;
        let found = things
            .iter()
            .filter(|thing| thing.kind != CALENDAR && thing.id == calendar.id);
        match &given_to {
            GivenTo::Person(to) => {
                if handed(gone, calendar, to)? {
                    for thing in found {
                        handed(gone, thing, to)?;
                    }
                    store::give_calendar(id, to)?;
                }
            }
            _ if calendar.shares.is_empty() => {
                gone.unregister(calendar)?;
                for thing in found {
                    gone.unregister(thing)?;
                }
                store::drop_calendar(id)?;
            }
            _ => acloud::log::info!("calendar {id} stays with the others"),
        }
    }
    Ok(())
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
