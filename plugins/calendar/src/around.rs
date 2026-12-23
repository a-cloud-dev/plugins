use acloud::collections::{self, Alarm};
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::shell::AgendaEntry;
use acloud::{Subject, Timestamp};

use crate::calendars;
use crate::ical;
use crate::settings;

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

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::prelude::*;
    use acloud::{Subject, live};

    #[on(platform::COLLECTION_CHANGED)]
    fn calendar_changed(calendar: String) -> Result<()> {
        live::changed(Subject::new("calendar", calendar))
    }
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

#[acloud::on_alarm]
fn remind(alarm: Alarm) -> Result<()> {
    Notification::new("reminder", &alarm.about, path(&alarm.key.uid, alarm.start))
        .argument("title", &alarm.title)
        .key(&alarm.id)
        .send(&[alarm.person])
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
    let span = collections::between(&ids, start, end, None)?;
    let mut entries: Vec<AgendaEntry> = span
        .occurrences
        .iter()
        .filter_map(|occurrence| {
            let object = span
                .objects
                .iter()
                .find(|object| object.key == occurrence.key)?;
            let event = ical::view(&object.data, &object.key.collection).ok()?;
            let calendar = shown
                .iter()
                .find(|found| found.id == object.key.collection)?;
            Some(AgendaEntry {
                about: Subject::new("calendar", &object.key.collection),
                title: event.fields.title,
                detail: if event.fields.location.is_empty() {
                    calendar.name.clone()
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
