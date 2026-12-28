use std::cell::Cell;

use acloud::Result;

use crate::{access, dates, once};

const LOCAL: &str = "SELECT cast(extract(epoch FROM (to_timestamp($1) AT TIME ZONE $2)) AS bigint)";

const LATEST_START: i64 = 13 * 3_600;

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
    dates::date_text(clock())
}

pub fn days_between(start: i64, end: i64) -> (String, String) {
    let into_day = match offset() {
        0 => LATEST_START,
        known => known,
    };
    let last = end - dates::DAY + into_day;
    (dates::date_text(start + into_day), dates::date_text(last))
}
