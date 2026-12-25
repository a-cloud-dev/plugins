use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::{Subject, Timestamp, live};

use crate::dates::DATES_CHANGED;
use crate::provider::Reminder;
use crate::store::Facts;

pub fn changed(calendar: &str) -> Result<()> {
    live::changed(Subject::new("calendar", calendar))?;
    DATES_CHANGED.publish(calendar)
}

pub fn path_of(facts: &Facts) -> String {
    path(&facts.uid, Timestamp::from_unix_seconds(facts.starts))
}

pub fn path(uid: &str, start: Timestamp) -> String {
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
