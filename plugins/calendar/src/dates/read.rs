use std::collections::BTreeMap;

use acloud::prelude::*;
use acloud::{Timestamp, log};

use super::key;
use crate::api::dates::{Attendee, BusyTimes, Dated, Taken};
use crate::calendars as held;
use crate::events::range::check_span;
use crate::ical::model::EventStatus;
use crate::ical::{self, EventFields, EventView};
use crate::provider::{self, Calendar, Occurrence, Role, Span, Stored};

pub fn calendars() -> Result<Vec<String>> {
    Ok(held::held()?.into_iter().map(|found| found.id).collect())
}

fn guests(fields: &EventFields) -> Vec<Attendee> {
    fields
        .participants
        .values()
        .map(|person| Attendee {
            name: person.name.clone(),
            address: person.email.clone(),
        })
        .collect()
}

struct Read {
    view: EventView,
    masked: bool,
}

fn read(object: &Stored) -> Option<Read> {
    let view = ical::view(&object.data, &object.key.calendar)
        .inspect_err(|error| log::warn!("unreadable event: {}", error.message()))
        .ok()?;
    Some(Read {
        view,
        masked: object.masked,
    })
}

fn dated(app: &str, read: &Read, one: &Occurrence) -> Option<Dated> {
    let fields = ical::at(&read.view, one.start.unix_seconds());
    if fields.status == EventStatus::Cancelled {
        return None;
    }
    let shown = |text: &str| {
        if read.masked {
            String::new()
        } else {
            text.to_owned()
        }
    };
    let key = key::of(app, &read.view.uid).filter(|_| !read.masked);
    Some(Dated {
        uid: read.view.uid.clone(),
        key,
        calendar: read.view.calendar_id.clone(),
        title: shown(&fields.title),
        place: shown(&fields.location),
        guests: if read.masked {
            Vec::new()
        } else {
            guests(&fields)
        },
        start: one.start.unix_seconds(),
        end: one.end.unix_seconds(),
        whole_day: fields.show_without_time,
        busy_only: read.masked,
    })
}

fn all(app: &str, span: &Span) -> Vec<Dated> {
    let views: BTreeMap<_, _> = span
        .events
        .iter()
        .filter_map(|object| Some((&object.key, read(object)?)))
        .collect();
    span.occurrences
        .iter()
        .filter_map(|one| dated(app, views.get(&one.key)?, one))
        .collect()
}

fn once_each(mut found: Vec<Dated>, own: &[Calendar]) -> Vec<Dated> {
    let is_of_others = |one: &Dated| {
        !own.iter()
            .any(|calendar| calendar.id == one.calendar && calendar.role == Role::Owner)
    };
    found.sort_by_cached_key(|one| {
        let place = (one.start, one.end, one.uid.clone());
        (place, one.busy_only, is_of_others(one))
    });
    found.dedup_by(|a, b| (a.start, a.end, &a.uid) == (b.start, b.end, &b.uid));
    found
}

pub fn between(app: &str, from: i64, to: i64) -> Result<Vec<Dated>> {
    check_span(from, to)?;
    let calendars = held::held()?;
    if calendars.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<&str> = calendars.iter().map(|one| one.id.as_str()).collect();
    let at = Timestamp::from_unix_seconds;
    let mut found = Vec::new();
    let mut after = None;
    loop {
        let span = provider::between(&ids, at(from), at(to), after.as_deref())?;
        found.extend(all(app, &span));
        after = span.next;
        if after.is_none() {
            return Ok(once_each(found, &calendars));
        }
    }
}

pub fn busy(people: &[String], from: i64, to: i64) -> Result<Vec<BusyTimes>> {
    let people: Vec<&str> = people.iter().map(String::as_str).collect();
    let at = Timestamp::from_unix_seconds;
    let found = provider::free_times(&people, (at(from), at(to)), None)?;
    let shown = found.into_iter().map(|one| BusyTimes {
        person: one.person,
        is_visible: one.visible,
        taken: one
            .taken
            .into_iter()
            .map(|span| Taken {
                start: span.start.unix_seconds(),
                end: span.end.unix_seconds(),
                is_tentative: span.tentative,
            })
            .collect(),
    });
    Ok(shown.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DATA: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:m1@chat\r\nDTSTART:20270302T090000Z\r\nDTEND:20270302T100000Z\r\nSUMMARY:Busy\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    fn told(calendar: &str, masked: bool) -> Result<Option<Dated>> {
        let read = Read {
            view: ical::view(DATA, calendar)?,
            masked,
        };
        let one = Occurrence {
            key: provider::Key::new(calendar, "m1@chat"),
            start: Timestamp::from_unix_seconds(1_803_978_000),
            end: Timestamp::from_unix_seconds(1_803_981_600),
        };
        Ok(dated("chat", &read, &one))
    }

    #[test]
    fn free_and_busy_tells_neither_words_nor_the_key() -> Result<()> {
        let seen = told("55", true)?.ok_or_else(Error::not_found)?;
        assert!(seen.busy_only && seen.key.is_none());
        assert!(seen.title.is_empty() && seen.guests.is_empty());
        Ok(())
    }

    #[test]
    fn the_copy_with_the_words_stays() -> Result<()> {
        let both = [told("55", true)?, told("1", false)?];
        let left = once_each(both.into_iter().flatten().collect(), &[]);
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].key.as_deref(), Some("m1"));
        Ok(())
    }
}
