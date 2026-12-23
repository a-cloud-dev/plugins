use acloud::collections;
use acloud::prelude::*;
use acloud::{Timestamp, log};
use serde::Serialize;

use super::shown;
use crate::calendars;
use crate::ical::EventView;

const LONGEST_SPAN: i64 = 420 * 86_400;

#[acloud::data]
pub struct Asked {
    pub from: i64,
    pub to: i64,
    pub after: Option<String>,
}

#[derive(Serialize)]
pub struct EventRange {
    pub events: Vec<EventView>,
    pub next: Option<String>,
}

pub fn check_span(from: i64, to: i64) -> Result<()> {
    if from >= to || to - from > LONGEST_SPAN {
        return Err(Error::invalid("ask for a span of up to 14 months"));
    }
    Ok(())
}

pub fn between(asked: &Asked) -> Result<EventRange> {
    check_span(asked.from, asked.to)?;
    let held = calendars::held()?;
    let ids: Vec<&str> = held.iter().map(|found| found.id.as_str()).collect();
    if ids.is_empty() {
        return Ok(EventRange {
            events: Vec::new(),
            next: None,
        });
    }
    let at = Timestamp::from_unix_seconds;
    let span = collections::between(&ids, at(asked.from), at(asked.to), asked.after.as_deref())?;
    let events = span
        .objects
        .iter()
        .filter(|object| object.component == "VEVENT")
        .filter_map(|object| {
            shown(object)
                .inspect_err(|error| log::warn!("unreadable event: {}", error.message()))
                .ok()
        })
        .collect();
    Ok(EventRange {
        events,
        next: span.next,
    })
}
