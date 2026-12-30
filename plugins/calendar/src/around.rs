use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::{Subject, Timestamp, live};

use crate::dates::DATES_CHANGED;
use crate::provider::Reminder;
use crate::store::Facts;

const MOST_WATCHED: usize = 16;

fn group_of(calendar: &str) -> Subject {
    let id = calendar.parse::<usize>().unwrap_or_default();
    Subject::new("calendar-group", id % MOST_WATCHED)
}

pub fn watched(calendars: &[&str]) -> Vec<Subject> {
    if calendars.len() <= MOST_WATCHED {
        let each = calendars.iter();
        return each.map(|id| Subject::new("calendar", id)).collect();
    }
    let mut groups = Vec::new();
    for group in calendars.iter().map(|id| group_of(id)) {
        if !groups.contains(&group) {
            groups.push(group);
        }
    }
    groups
}

pub fn changed(calendar: &str) -> Result<()> {
    live::changed(Subject::new("calendar", calendar))?;
    live::changed(group_of(calendar))?;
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

pub fn task_path(uid: &str) -> String {
    let at = path(uid, Timestamp::from_unix_seconds(0));
    at.split_once("&at=")
        .map_or(at.clone(), |(path, _)| path.to_owned())
}

pub fn remind(reminder: &Reminder) -> Result<()> {
    let about = Subject::new("calendar", &reminder.key.calendar);
    Notification::new("reminder", &about, path(&reminder.key.uid, reminder.start))
        .argument("title", &reminder.title)
        .key(&reminder.id)
        .send(std::slice::from_ref(&reminder.person))
        .map(drop)
}
