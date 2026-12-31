use acloud::log;
use acloud::prelude::*;

use super::readable;
use crate::birthdays::{self, Place};
use crate::ical::EventView;
use crate::provider;
use crate::provider::{Access, Span};
use crate::room::{self, Room};

const FROM_THE_FIRST: &str = "0";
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
    page(asked, provider::held_between)
}

fn shown_in(open: &[Access], asked: &Asked) -> Result<EventRange> {
    check_span(asked.from, asked.to)?;
    page(asked, |span, after| provider::held_in(open, span, after))
}

fn page(
    asked: &Asked,
    held: impl FnOnce((i64, i64), Option<&str>) -> Result<Span>,
) -> Result<EventRange> {
    let (span, mut room) = ((asked.from, asked.to), Room::of(room::EVENTS));
    let after = asked.after.as_deref();
    let Some(place) = Place::read(after) else {
        return shown(held(span, after)?, Vec::new(), &mut room);
    };
    let born = birthdays::events(span, &place, &mut room)?;
    match born.next {
        Some(next) => Ok(EventRange {
            events: born.events,
            next: Some(next.write()),
        }),
        None => shown(held(span, None)?, born.events, &mut room),
    }
}

fn shown(span: Span, mut events: Vec<EventView>, room: &mut Room) -> Result<EventRange> {
    let mut last = FROM_THE_FIRST.to_owned();
    for object in &span.events {
        match readable(object) {
            Ok(view) if room.takes(&view)? => events.push(view),
            Ok(_) if !events.is_empty() => {
                return Ok(EventRange {
                    events,
                    next: Some(last),
                });
            }
            Ok(_) => log::warn!("an event is too large to be shown"),
            Err(error) => log::warn!("unreadable event: {}", error.message()),
        }
        last = object.id.to_string();
    }
    Ok(EventRange {
        events,
        next: span.next,
    })
}
