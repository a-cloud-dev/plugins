use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::shell::AgendaEntry;
use acloud::{Subject, Timestamp, live};

use crate::calendars;
use crate::dates::DATES_CHANGED;
use crate::ical;
use crate::ical::model::EventStatus;
use crate::provider::{self, Reminder};
use crate::settings;

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::prelude::*;

    #[on(platform::COLLECTION_CHANGED)]
    fn calendar_changed(calendar: String) -> Result<()> {
        super::changed(&calendar)
    }

    #[on(platform::MAIL_CHANGED)]
    fn mail_changed(person: String) -> Result<()> {
        crate::answers::arrived(&person)
    }
}

#[acloud::shell]
mod home {
    use acloud::Timestamp;
    use acloud::prelude::*;
    use acloud::shell::AgendaEntry;

    #[agenda]
    fn upcoming(start: Timestamp, end: Timestamp, limit: u32) -> Result<Vec<AgendaEntry>> {
        super::upcoming(start, end, limit)
    }
}

pub fn changed(calendar: &str) -> Result<()> {
    live::changed(Subject::new("calendar", calendar))?;
    DATES_CHANGED.publish(calendar)
}

fn path(uid: &str, start: Timestamp) -> String {
    let encoded: String = uid
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                char::from(byte).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect();
    format!("/?event={encoded}&at={}", start.unix_seconds())
}

pub fn remind(reminder: &Reminder) -> Result<()> {
    let about = Subject::new("calendar", &reminder.key.calendar);
    Notification::new("reminder", &about, path(&reminder.key.uid, reminder.start))
        .argument("title", &reminder.title)
        .key(&reminder.id)
        .send(std::slice::from_ref(&reminder.person))
        .map(drop)
}

fn upcoming(start: Timestamp, end: Timestamp, limit: u32) -> Result<Vec<AgendaEntry>> {
    let hidden = settings::mine()?.hidden;
    let shown: Vec<_> = calendars::held()?
        .into_iter()
        .filter(|found| !hidden.contains(&found.id))
        .collect();
    let ids: Vec<&str> = shown.iter().map(|found| found.id.as_str()).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let span = provider::between(&ids, start, end, None)?;
    let mut entries: Vec<AgendaEntry> = span
        .occurrences
        .iter()
        .filter_map(|occurrence| {
            let object = span
                .events
                .iter()
                .find(|object| object.key == occurrence.key)?;
            let event = ical::view(&object.data, &object.key.calendar).ok()?;
            if event.fields.status == EventStatus::Cancelled {
                return None;
            }
            let calendar = shown.iter().find(|found| found.id == object.key.calendar)?;
            Some(AgendaEntry {
                about: Subject::new("calendar", &object.key.calendar),
                title: event.fields.title,
                detail: if event.fields.location.is_empty() {
                    calendar.details.name.clone()
                } else {
                    event.fields.location
                },
                path: path(&object.key.uid, occurrence.start),
                starts_at: Some(occurrence.start),
            })
        })
        .collect();
    entries.sort_by_key(|entry| entry.starts_at.map(Timestamp::unix_seconds));
    entries.truncate(limit as usize);
    Ok(entries)
}
