use std::collections::BTreeMap;

use acloud::Timestamp;
use acloud::prelude::*;
use chrono::{DateTime, Offset, TimeZone};
use chrono_tz::Tz;
use serde::Serialize;

use super::range::check_span;
use crate::ical;
use crate::provider::{self, Access, Key, Occurrence, Span, Stored};

const DAY: i64 = 86_400;
const LONGEST_SHOWN: i64 = 31;

#[acloud::data]
pub struct Asked {
    pub from: i64,
    pub to: i64,
    pub zone: String,
    pub after: Option<String>,
}

pub type Counts = BTreeMap<i64, u32>;

#[derive(Default, Serialize)]
pub struct Days {
    pub calendars: BTreeMap<String, Counts>,
    pub next: Option<String>,
}

fn has_wall_clock(data: &str) -> bool {
    let body = data.split("BEGIN:VEVENT").nth(1).unwrap_or(data);
    body.lines()
        .find(|line| line.starts_with("DTSTART"))
        .is_some_and(|line| !line.contains("TZID=") && !line.trim_end().ends_with('Z'))
}

fn local(at: Timestamp, zone: Option<Tz>) -> i64 {
    let seconds = at.unix_seconds();
    let offset = zone
        .zip(DateTime::from_timestamp(seconds, 0))
        .map_or(0, |(zone, time)| {
            let found = zone.offset_from_utc_datetime(&time.naive_utc());
            i64::from(found.fix().local_minus_utc())
        });
    seconds + offset
}

fn days_of(taken: &Occurrence, zone: Option<Tz>) -> std::ops::RangeInclusive<i64> {
    let start = local(taken.start, zone);
    let first = start.div_euclid(DAY);
    let end = (local(taken.end, zone) - 1).max(start).div_euclid(DAY);
    first..=end.min(first + LONGEST_SHOWN)
}

fn zones(objects: &[Stored], zone: Tz) -> BTreeMap<&Key, Option<Tz>> {
    objects
        .iter()
        .map(|object| (&object.key, (!has_wall_clock(&object.data)).then_some(zone)))
        .collect()
}

fn add(days: &mut Days, span: &Span, zone: Tz) {
    let zones = zones(&span.events, zone);
    for taken in &span.occurrences {
        let Some(zone) = zones.get(&taken.key) else {
            continue;
        };
        let counts = days
            .calendars
            .entry(taken.key.calendar.clone())
            .or_default();
        for day in days_of(taken, *zone) {
            *counts.entry(day).or_default() += 1;
        }
    }
}

fn add_singles(days: &mut Days, open: &[Access], asked: &Asked, zone: Tz) -> Result<()> {
    for held in open {
        let id = held.calendar.id.to_string();
        for (first, last, count) in provider::tally(held, (asked.from, asked.to), zone.name())? {
            let counts = days.calendars.entry(id.clone()).or_default();
            for day in first..=last.min(first + LONGEST_SHOWN) {
                *counts.entry(day).or_default() += u32::try_from(count).unwrap_or(u32::MAX);
            }
        }
    }
    Ok(())
}

pub fn count(asked: &Asked) -> Result<Days> {
    check_span(asked.from, asked.to)?;
    let zone = ical::zone(&asked.zone).ok_or_else(|| Error::invalid("unknown time zone"))?;
    let open = provider::open()?;
    let after = asked.after.as_deref();
    let span = provider::series_between(&open, (asked.from, asked.to), after)?;
    let mut days = Days::default();
    if after.is_none() {
        add_singles(&mut days, &open, asked, zone)?;
    }
    add(&mut days, &span, zone);
    days.next = span.next;
    Ok(days)
}
