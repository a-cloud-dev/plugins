use acloud::prelude::*;

use super::shown;
use crate::calendars;
use crate::ical::EventView;
use crate::provider;

const CANDIDATES: u32 = 200;
const LONGEST_TERM: usize = 100;

pub fn search(text: &str) -> Result<Vec<EventView>> {
    let term = text.trim();
    if term.is_empty() {
        return Ok(Vec::new());
    }
    if term.len() > LONGEST_TERM {
        return Err(Error::invalid("search for at most 100 characters"));
    }
    let held = calendars::held()?;
    let ids: Vec<&str> = held.iter().map(|found| found.id.as_str()).collect();
    let keys = provider::titled(&ids, term, CANDIDATES)?;
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let objects = provider::get(&keys)?;
    Ok(objects
        .iter()
        .filter(|object| object.is_event && !object.masked)
        .filter_map(|object| shown(object).ok())
        .collect())
}
