use acloud::log;
use acloud::prelude::*;

use super::readable;
use crate::birthdays;
use crate::ical::EventView;
use crate::provider;
use crate::provider::{Access, Span};
use crate::room::{self, Room};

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

pub fn drawn_first(view: &str, now: i64, open: &[Access]) -> Result<Drawn> {
    let (before, after) = if view == "month" {
        MONTH_AROUND
    } else {
        WEEK_AROUND
    };
    let today = now - now.rem_euclid(DAY);
    let (from, to) = (today + before * DAY, today + after * DAY);
    let asked = Asked {
        from,
        to,
        after: None,
    };
    let range = shown_in(open, &asked)?;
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
    shown(span, asked)
}

fn shown_in(open: &[Access], asked: &Asked) -> Result<EventRange> {
    check_span(asked.from, asked.to)?;
    let span = provider::held_in(open, (asked.from, asked.to), asked.after.as_deref())?;
    shown(span, asked)
}

fn born(asked: &Asked, room: &mut Room) -> Result<Vec<EventView>> {
    if asked.after.is_some() {
        return Ok(Vec::new());
    }
    let mut fitting = Vec::new();
    for view in birthdays::events(asked.from, asked.to)? {
        if !room.takes(&view)? {
            log::warn!("not every birthday is shown");
            break;
        }
        fitting.push(view);
    }
    Ok(fitting)
}

fn shown(span: Span, asked: &Asked) -> Result<EventRange> {
    let mut room = Room::of(room::EVENTS);
    let mut events = born(asked, &mut room)?;
    let mut last = None;
    for object in &span.events {
        match readable(object) {
            Ok(view) if room.takes(&view)? => events.push(view),
            Ok(_) if !events.is_empty() => {
                return Ok(EventRange { events, next: last });
            }
            Ok(_) => log::warn!("an event is too large to be shown"),
            Err(error) => log::warn!("unreadable event: {}", error.message()),
        }
        last = Some(object.id.to_string());
    }
    Ok(EventRange {
        events,
        next: span.next,
    })
}
