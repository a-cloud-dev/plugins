use acloud::collections::{self, Filter, Key};
use acloud::prelude::*;

use super::shown;
use crate::calendars;
use crate::ical::EventView;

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
    let filter = Filter {
        text: Some(term.to_owned()),
        category: None,
    };
    let entries = collections::entries(&ids, &filter, None, CANDIDATES)?;
    let keys: Vec<Key> = entries.items.into_iter().map(|entry| entry.key).collect();
    if keys.is_empty() {
        return Ok(Vec::new());
    }
    let objects = collections::get(&keys)?.items;
    Ok(objects
        .iter()
        .filter(|object| object.component == "VEVENT" && !object.masked)
        .filter_map(|object| shown(object).ok())
        .collect())
}
