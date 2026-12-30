use acloud::prelude::*;

use super::shown;
use crate::birthdays;
use crate::calendars;
use crate::ical::EventView;
use crate::ical::model::Participant;
use crate::plain::{holds, terms};
use crate::provider;
use crate::room::{self, Room};

const CANDIDATES: u32 = 50;
const LONGEST_TERM: usize = 100;

fn told(view: &EventView) -> String {
    let fields = &view.fields;
    let mut all = vec![&fields.title, &fields.location, &fields.description];
    let named = |one: &Participant| [one.name.clone(), one.email.clone()];
    let mut people: Vec<String> = fields.participants.values().flat_map(named).collect();
    for date in view.recurrence_overrides.values() {
        let patch = &date.patch;
        all.extend(
            patch
                .title
                .iter()
                .chain(&patch.location)
                .chain(&patch.description),
        );
        let guests = patch.participants.iter().flat_map(|all| all.values());
        people.extend(guests.flat_map(named));
    }
    let texts: Vec<&str> = all.into_iter().chain(&people).map(String::as_str).collect();
    texts.join("\n")
}

pub fn search(text: &str) -> Result<Vec<EventView>> {
    let terms = terms(text);
    if terms.is_empty() {
        return Ok(Vec::new());
    }
    if text.trim().len() > LONGEST_TERM {
        return Err(Error::invalid("search for at most 100 characters"));
    }
    let mut found = stored(&terms)?;
    let named = birthdays::coming()?.into_iter();
    found.extend(named.filter(|view| holds(&told(view), &terms)));
    Ok(found)
}

fn stored(terms: &[String]) -> Result<Vec<EventView>> {
    let held = calendars::held()?;
    let ids: Vec<&str> = held.iter().map(|found| found.id.as_str()).collect();
    let keys = provider::worded(&ids, terms, CANDIDATES)?;
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let objects = provider::get(&keys)?;
    let mut room = Room::of(room::EVENTS);
    objects
        .iter()
        .filter(|object| object.is_event && !object.masked)
        .filter_map(|object| shown(object).ok())
        .filter(|view| holds(&told(view), terms))
        .map(EventView::shortened)
        .filter_map(|view| {
            room.takes(&view)
                .map(|fits| fits.then_some(view))
                .transpose()
        })
        .collect()
}
