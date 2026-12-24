use acloud::ErrorKind;
use acloud::prelude::*;

use crate::calendar::{self, Planned, Repeat};

const APP: &str = "chat";

pub struct Dated {
    pub key: Option<String>,
    pub uid: String,
    pub title: String,
    pub place: String,
    pub people: Vec<String>,
    pub start: Timestamp,
    pub end: Timestamp,
    pub all_day: bool,
    pub busy: bool,
}

pub struct Span<'a> {
    pub zone: &'a str,
    pub start: &'a str,
    pub end: &'a str,
    pub repeat: &'a str,
}

pub struct Entry<'a> {
    pub key: &'a str,
    pub title: &'a str,
    pub text: &'a str,
    pub place: &'a str,
    pub guests: Vec<String>,
}

fn is_local(time: &str) -> bool {
    time.len() == 19
        && time.char_indices().all(|(at, letter)| match at {
            4 | 7 => letter == '-',
            10 => letter == 'T',
            13 | 16 => letter == ':',
            _ => letter.is_ascii_digit(),
        })
}

fn repeat_of(name: &str) -> Result<Repeat> {
    match name {
        "" => Ok(Repeat::Never),
        "daily" => Ok(Repeat::Daily),
        "workdays" => Ok(Repeat::Workdays),
        "weekly" => Ok(Repeat::Weekly),
        "monthly" => Ok(Repeat::Monthly),
        _ => Err(Error::invalid("problem.state")),
    }
}

pub fn checked(span: &Span<'_>) -> Result<()> {
    let is_zone = |letter: char| letter.is_ascii_alphanumeric() || "/_+-".contains(letter);
    let is_fine = !span.zone.is_empty() && span.zone.len() < 64 && span.zone.chars().all(is_zone);
    if !is_fine || !is_local(span.start) || !is_local(span.end) {
        return Err(Error::invalid("problem.time"));
    }
    repeat_of(span.repeat).map(drop)
}

pub fn plan(entry: Entry<'_>, span: &Span<'_>) -> Result<()> {
    let wanted = Planned {
        key: entry.key.to_owned(),
        title: entry.title.to_owned(),
        text: entry.text.to_owned(),
        place: entry.place.to_owned(),
        time_zone: span.zone.to_owned(),
        start: span.start.to_owned(),
        end: span.end.to_owned(),
        repeat: repeat_of(span.repeat)?,
        guests: entry.guests,
    };
    calendar::plan(APP, &wanted)
}

pub fn cancel(key: &str) -> Result<bool> {
    calendar::cancel(APP, key)
}

fn read(date: calendar::Dated) -> Dated {
    Dated {
        start: Timestamp::from_unix_seconds(date.start),
        end: Timestamp::from_unix_seconds(date.end),
        key: date.key,
        uid: date.uid,
        title: date.title,
        place: date.place,
        people: date.guests.into_iter().map(|guest| guest.name).collect(),
        all_day: date.whole_day,
        busy: date.busy_only,
    }
}

fn if_there<T>(answer: Result<T>) -> Result<Option<T>> {
    match answer {
        Err(error) if error.kind() == ErrorKind::Unavailable => Ok(None),
        answer => answer.map(Some),
    }
}

pub fn between(start: Timestamp, end: Timestamp) -> Result<Option<Vec<Dated>>> {
    let found = calendar::between(APP, start.unix_seconds(), end.unix_seconds());
    Ok(if_there(found)?.map(|dates| dates.into_iter().map(read).collect()))
}

pub fn calendars() -> Result<Vec<String>> {
    Ok(if_there(calendar::calendars())?.unwrap_or_default())
}
