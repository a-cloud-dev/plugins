use std::collections::BTreeMap;

use acloud::Timestamp;
use acloud::collections::{self, Key, Object, Occurrence, Span};
use acloud::prelude::*;
use chrono::{DateTime, Offset, TimeZone};
use chrono_tz::Tz;
use serde::Serialize;

use super::range::check_span;
use crate::calendars;
use crate::ical;

const DAY: i64 = 86_400;
const LONGEST_SHOWN: i64 = 31;

#[acloud::data]
pub struct Asked {
    pub from: i64,
    pub to: i64,
    pub zone: String,
}

pub type Counts = BTreeMap<i64, u32>;

#[derive(Serialize)]
pub struct Days {
    pub calendars: BTreeMap<String, Counts>,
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

fn zones(objects: &[Object], zone: Tz) -> BTreeMap<&Key, Option<Tz>> {
    objects
        .iter()
        .filter(|object| object.component == "VEVENT")
        .map(|object| (&object.key, (!has_wall_clock(&object.data)).then_some(zone)))
        .collect()
}

fn add(days: &mut Days, span: &Span, zone: Tz) {
    let zones = zones(&span.objects, zone);
    for taken in &span.occurrences {
        let Some(zone) = zones.get(&taken.key) else {
            continue;
        };
        let counts = days
            .calendars
            .entry(taken.key.collection.clone())
            .or_default();
        for day in days_of(taken, *zone) {
            *counts.entry(day).or_default() += 1;
        }
    }
}

pub fn count(asked: &Asked) -> Result<Days> {
    check_span(asked.from, asked.to)?;
    let zone = ical::zone(&asked.zone).ok_or_else(|| Error::invalid("unknown time zone"))?;
    let held = calendars::held()?;
    let ids: Vec<&str> = held.iter().map(|found| found.id.as_str()).collect();
    let mut days = Days {
        calendars: BTreeMap::new(),
    };
    let (from, to) = (
        Timestamp::from_unix_seconds(asked.from),
        Timestamp::from_unix_seconds(asked.to),
    );
    let mut after = None;
    while !ids.is_empty() {
        let span = collections::between(&ids, from, to, after.as_deref())?;
        add(&mut days, &span, zone);
        after = span.next;
        if after.is_none() {
            break;
        }
    }
    Ok(days)
}
