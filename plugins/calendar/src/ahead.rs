use std::collections::HashMap;

use acloud::prelude::*;
use acloud::shell::AgendaEntry;
use acloud::{Subject, Timestamp};

use crate::calendars;
use crate::ical::model::{EventFields, EventStatus, ParticipationStatus};
use crate::ical::{self, EventView};
use crate::provider::{self, Calendar, Key, Occurrence};
use crate::words::Words;
use crate::{around, invitations, settings};

const DAY: i64 = 86_400;

#[acloud::shell]
mod home {
    use acloud::Timestamp;
    use acloud::prelude::*;
    use acloud::shell::AgendaEntry;

    #[agenda]
    fn upcoming(start: Timestamp, end: Timestamp, limit: u32) -> Result<Vec<AgendaEntry>> {
        super::upcoming((start, end), limit)
    }
}

struct Asked {
    span: (i64, i64),
    shift: i64,
    own: Vec<String>,
    untitled: &'static str,
}

fn shift_of(zone: Option<&str>, start: i64) -> i64 {
    let known = ical::shift(zone, start);
    if (start + known).rem_euclid(DAY) == 0 {
        return known;
    }
    let to_midnight = (-start).rem_euclid(DAY);
    if to_midnight > DAY / 2 {
        to_midnight - DAY
    } else {
        to_midnight
    }
}

impl Asked {
    fn of(span: (Timestamp, Timestamp)) -> Result<Self> {
        let me = me()?;
        let span = (span.0.unix_seconds(), span.1.unix_seconds());
        let own = invitations::mine()?;
        Ok(Self {
            span,
            shift: shift_of(me.time_zone.as_deref(), span.0),
            own: own.iter().map(|address| ical::short(address)).collect(),
            untitled: Words::of(me.language.as_deref()).untitled,
        })
    }

    fn widest(&self) -> (Timestamp, Timestamp) {
        let (from, to) = self.span;
        let at = Timestamp::from_unix_seconds;
        (at(from + self.shift.min(0)), at(to + self.shift.max(0)))
    }

    fn start_of(&self, found: &Occurrence, fields: &EventFields) -> Option<i64> {
        let floats = fields.show_without_time || fields.time_zone.is_none();
        let shift = if floats { self.shift } else { 0 };
        let start = found.start.unix_seconds() - shift;
        let end = found.end.unix_seconds() - shift;
        let is_moment = start == end && start >= self.span.0;
        (start < self.span.1 && (end > self.span.0 || is_moment)).then_some(start)
    }

    fn is_off(&self, fields: &EventFields) -> bool {
        let has_declined = self.own.iter().any(|own| {
            let me = fields.participants.get(own);
            me.is_some_and(|me| me.participation_status == ParticipationStatus::Declined)
        });
        has_declined || fields.status == EventStatus::Cancelled
    }

    fn entry(
        &self,
        found: &Occurrence,
        view: &EventView,
        calendar: &Calendar,
    ) -> Option<AgendaEntry> {
        let fields = ical::at(view, found.start.unix_seconds());
        let start = self.start_of(found, &fields)?;
        if self.is_off(&fields) {
            return None;
        }
        let or = |text: String, other: &str| match text.trim() {
            "" => other.to_owned(),
            _ => text,
        };
        Some(AgendaEntry {
            about: Subject::new("calendar", &found.key.calendar),
            title: or(fields.title, self.untitled),
            detail: or(fields.location, &calendar.details.name),
            path: around::path(&found.key.uid, found.start),
            starts_at: (!fields.show_without_time).then(|| Timestamp::from_unix_seconds(start)),
        })
    }
}

fn named(key: &Key) -> (&str, &str) {
    (&key.calendar, &key.uid)
}

fn upcoming(span: (Timestamp, Timestamp), limit: u32) -> Result<Vec<AgendaEntry>> {
    let hidden = settings::mine()?.hidden;
    let mut shown = calendars::held()?;
    shown.retain(|found| !hidden.contains(&found.id));
    let ids: Vec<&str> = shown.iter().map(|found| found.id.as_str()).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let asked = Asked::of(span)?;
    let (from, to) = asked.widest();
    let found = provider::between(&ids, from, to, None)?;
    let views: HashMap<_, _> = found
        .events
        .iter()
        .filter_map(|event| {
            let view = ical::view(&event.data, &event.key.calendar).ok()?;
            Some((named(&event.key), view))
        })
        .collect();
    let entries = found.occurrences.iter().filter_map(|occurrence| {
        let calendar = shown.iter().find(|one| one.id == occurrence.key.calendar)?;
        asked.entry(occurrence, views.get(&named(&occurrence.key))?, calendar)
    });
    let mut entries: Vec<AgendaEntry> = entries.collect();
    entries.sort_by_key(|entry| entry.starts_at.map(Timestamp::unix_seconds));
    entries.truncate(limit as usize);
    Ok(entries)
}
