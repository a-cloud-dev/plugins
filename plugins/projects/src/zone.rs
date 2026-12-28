use std::cell::Cell;
use std::collections::HashMap;
use std::ops::Range;

use acloud::{Result, directory};

use crate::{access, dates, once};

const LOCAL: &str = "SELECT cast(extract(epoch FROM (to_timestamp($1) AT TIME ZONE $2)) AS bigint)";

const HOUR: i64 = 3_600;
const LATEST_START: i64 = 13 * HOUR;
const MORNING: Range<i64> = 7..12;

#[derive(Clone, Copy)]
pub struct Clock {
    pub now: i64,
    pub offset: i64,
}

thread_local! {
    static SET: Cell<Option<Clock>> = const { Cell::new(None) };
}

impl Clock {
    pub fn at(now: i64, zone: &str) -> Result<Self> {
        if zone.is_empty() || zone == "UTC" {
            return Ok(Self { now, offset: 0 });
        }
        let found: Option<(i64,)> = acloud::db::statement(LOCAL)
            .bind(now)
            .bind(zone.to_owned())
            .one()?;
        let offset = found.map_or(0, |(local,)| local - now);
        Ok(Self { now, offset })
    }

    pub fn local(self) -> i64 {
        self.now + self.offset
    }

    pub fn day(self) -> i64 {
        self.local().div_euclid(dates::DAY)
    }

    pub fn date(self) -> String {
        dates::date_text(self.local())
    }

    pub fn is_morning(self) -> bool {
        MORNING.contains(&(self.local().rem_euclid(dates::DAY) / HOUR))
    }

    pub fn midnight(self, day: i64) -> i64 {
        day * dates::DAY - self.offset
    }
}

fn of_person(now: i64) -> Result<i64> {
    let zone = acloud::me()?.time_zone.unwrap_or_default();
    Clock::at(now, &zone).map(|clock| clock.offset)
}

pub fn here() -> Clock {
    if let Some(set) = SET.get() {
        return set;
    }
    let now = dates::now();
    let offset = match access::is_acting() {
        true => 0,
        false => once::of("zone".to_owned(), || of_person(now)).unwrap_or(0),
    };
    Clock { now, offset }
}

pub fn of_people(people: &[&str]) -> Result<Vec<Clock>> {
    let now = here().now;
    let mut known: HashMap<String, Clock> = HashMap::new();
    let mut clocks = Vec::with_capacity(people.len());
    for zone in directory::time_zones(people)? {
        let zone = zone.unwrap_or_default();
        let clock = match known.get(&zone) {
            Some(clock) => *clock,
            None => Clock::at(now, &zone).unwrap_or_else(|error| {
                acloud::log::warn!("no clock for a time zone, UTC instead: {error}");
                Clock { now, offset: 0 }
            }),
        };
        known.insert(zone, clock);
        clocks.push(clock);
    }
    Ok(clocks)
}

pub fn of(person: &str) -> Result<Clock> {
    let found = of_people(&[person])?.into_iter().next();
    Ok(found.unwrap_or(Clock {
        now: here().now,
        offset: 0,
    }))
}

pub fn within<T>(clock: Clock, work: impl FnOnce() -> T) -> T {
    let before = SET.replace(Some(clock));
    let result = work();
    SET.set(before);
    result
}

pub fn offset() -> i64 {
    here().offset
}

pub fn clock() -> i64 {
    here().local()
}

pub fn today() -> String {
    here().date()
}

pub fn days_between(start: i64, end: i64) -> (String, String) {
    let into_day = match offset() {
        0 => LATEST_START,
        known => known,
    };
    let last = end - dates::DAY + into_day;
    (dates::date_text(start + into_day), dates::date_text(last))
}
