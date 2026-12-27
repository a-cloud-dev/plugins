use chrono::NaiveDateTime;

use acloud_dav::xml::Element;
use acloud_dav::{Answer, CALDAV, Refusal};

const FIRST: i64 = -62_135_596_800;
const LAST: i64 = 253_402_300_799;

/// What a `calendar-query` asks for: a kind of component and a time.
pub type Query = (Option<String>, Option<(i64, i64)>);

fn moment(element: &Element, name: &str, otherwise: i64) -> Answer<i64> {
    let Some(text) = element.attr(name) else {
        return Ok(otherwise);
    };
    NaiveDateTime::parse_from_str(text.trim(), "%Y%m%dT%H%M%SZ")
        .map(|at| at.and_utc().timestamp())
        .map_err(|_| Refusal::bad_request("The time-range needs UTC date-times"))
}

pub fn read(root: &Element) -> Answer<Query> {
    if !root.is(CALDAV, "calendar-query") {
        return Err(Refusal::not_implemented("This report is not supported"));
    }
    let outer = root
        .child(CALDAV, "filter")
        .and_then(|filter| filter.child(CALDAV, "comp-filter"));
    let Some(outer) = outer else {
        return Ok((None, None));
    };
    let wanted = outer.child(CALDAV, "comp-filter").unwrap_or(outer);
    let time = wanted
        .child(CALDAV, "time-range")
        .or_else(|| outer.child(CALDAV, "time-range"));
    let range = match time {
        Some(time) => Some((moment(time, "start", FIRST)?, moment(time, "end", LAST)?)),
        None => None,
    };
    let kind = wanted.attr("name").filter(|name| *name != "VCALENDAR");
    Ok((kind.map(str::to_uppercase), range))
}
