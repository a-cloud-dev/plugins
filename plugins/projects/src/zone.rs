use acloud::Result;

use crate::{access, dates, once};

const OFFSET: &str = "SELECT cast(extract(epoch FROM (now() AT TIME ZONE $1)) - extract(epoch FROM (now() AT TIME ZONE 'UTC')) AS bigint)";

const LATEST_START: i64 = 13 * 3_600;

fn found() -> Result<i64> {
    let zone = acloud::me()?.time_zone;
    let Some(zone) = zone.filter(|zone| !zone.is_empty() && zone != "UTC") else {
        return Ok(0);
    };
    let found = acloud::db::statement(OFFSET).bind(zone).one()?;
    Ok(found.map_or(0, |(seconds,)| seconds))
}

pub fn offset() -> i64 {
    if access::is_acting() {
        return 0;
    }
    once::of("zone".to_owned(), found).unwrap_or(0)
}

pub fn clock() -> i64 {
    dates::now() + offset()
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
