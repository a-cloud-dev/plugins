use acloud::Timestamp;
use acloud::prelude::*;

use super::{Access, EVENT, Occurrence, Span, Stored, open};
use crate::store::{self, Head};

const LONGEST_SPAN: i64 = 427 * 86_400;
const PAGE: usize = 500;
const SERIES: usize = 200;
const PAGE_BYTES: usize = 2 * 1024 * 1024;

fn first_page(mut heads: Vec<Head>, after: i64, most: usize) -> (Vec<Head>, Option<String>) {
    heads.retain(|head| head.id.get() > after);
    heads.sort_by_key(|head| head.id);
    let mut bytes = 0;
    let fitting = heads.iter().take(most).take_while(|head| {
        let is_first = bytes == 0;
        bytes += usize::try_from(head.size).unwrap_or(PAGE_BYTES);
        is_first || bytes <= PAGE_BYTES
    });
    let count = fitting.count();
    let has_more = count < heads.len();
    heads.truncate(count);
    let last = heads.last().filter(|_| has_more);
    let next = last.map(|head| head.id.to_string());
    (heads, next)
}

fn spanned(open: &[Access], heads: Vec<Head>, (from, to): (i64, i64)) -> Result<Span> {
    let mut span = Span::default();
    for object in store::texts_of(open, heads)? {
        let taken = store::between(&object, from, to);
        if taken.is_empty() {
            continue;
        }
        let calendar = object.head.calendar;
        let Some(access) = open.iter().find(|one| one.calendar.id == calendar) else {
            continue;
        };
        let event = Stored::of(access.role, object);
        let at = Timestamp::from_unix_seconds;
        span.occurrences
            .extend(taken.into_iter().map(|(start, end)| Occurrence {
                key: event.key.clone(),
                start: at(start),
                end: at(end),
            }));
        span.events.push(event);
    }
    Ok(span)
}

pub fn tally(calendar: &Access, span: (i64, i64), zone: &str) -> Result<Vec<store::Tally>> {
    store::tally(calendar, span, zone)
}

pub fn series_between(
    open: &[Access],
    (from, to): (i64, i64),
    after: Option<&str>,
) -> Result<Span> {
    let after = page_of(after)?;
    let heads = open
        .iter()
        .map(|access| store::series_in_range(access, EVENT, from, to));
    let heads = heads.collect::<Result<Vec<_>>>()?;
    let (heads, next) = first_page(heads.concat(), after, SERIES);
    Ok(Span {
        next,
        ..spanned(open, heads, (from, to))?
    })
}

fn page_of(after: Option<&str>) -> Result<i64> {
    let after = after.map_or(Ok(0), str::parse);
    after.map_err(|_| Error::invalid("this page does not exist"))
}

fn read(open: &[Access], (from, to): (i64, i64), after: Option<&str>) -> Result<Span> {
    if from >= to || to - from > LONGEST_SPAN {
        return Err(Error::invalid("ask for at most 14 months at a time"));
    }
    let after = page_of(after)?;
    let heads = store::in_ranges(open, EVENT, from, to)?;
    let (heads, next) = first_page(heads, after, PAGE);
    Ok(Span {
        next,
        ..spanned(open, heads, (from, to))?
    })
}

pub fn held_between(span: (i64, i64), after: Option<&str>) -> Result<Span> {
    held_in(&open()?, span, after)
}

pub fn held_in(open: &[Access], span: (i64, i64), after: Option<&str>) -> Result<Span> {
    read(open, span, after)
}

pub fn between(
    calendars: &[&str],
    start: Timestamp,
    end: Timestamp,
    after: Option<&str>,
) -> Result<Span> {
    let open: Vec<Access> = calendars
        .iter()
        .map(|id| store::by_id(id).map_err(Error::from))
        .collect::<Result<_>>()?;
    read(&open, (start.unix_seconds(), end.unix_seconds()), after)
}
