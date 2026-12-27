use acloud::log;
use acloud::prelude::*;

use super::shown;
use crate::ical::EventView;
use crate::provider;

const LONGEST_SPAN: i64 = 420 * 86_400;

#[acloud::data]
pub struct Asked {
    pub from: i64,
    pub to: i64,
    pub after: Option<String>,
}

#[acloud::data]
pub struct EventRange {
    pub events: Vec<EventView>,
    pub next: Option<String>,
}

#[acloud::data]
pub struct Drawn {
    pub from: i64,
    pub to: i64,
    pub range: EventRange,
}

const DAY: i64 = 86_400;
const WEEK_AROUND: (i64, i64) = (-15, 22);
const MONTH_AROUND: (i64, i64) = (-38, 45);

pub fn drawn_first(view: &str, now: i64) -> Result<Drawn> {
    let (before, after) = if view == "month" {
        MONTH_AROUND
    } else {
        WEEK_AROUND
    };
    let today = now - now.rem_euclid(DAY);
    let (from, to) = (today + before * DAY, today + after * DAY);
    let range = between(&Asked {
        from,
        to,
        after: None,
    })?;
    Ok(Drawn { from, to, range })
}

pub fn check_span(from: i64, to: i64) -> Result<()> {
    if from >= to || to - from > LONGEST_SPAN {
        return Err(Error::invalid("ask for a span of up to 14 months"));
    }
    Ok(())
}

pub fn between(asked: &Asked) -> Result<EventRange> {
    check_span(asked.from, asked.to)?;
    let span = provider::held_between((asked.from, asked.to), asked.after.as_deref())?;
    let events = span
        .events
        .iter()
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
