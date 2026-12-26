use acloud::ErrorKind;
use acloud::prelude::*;

use crate::calendar::{self, Changes, Planned, Repeat};

const APP: &str = "chat";
const MOST_PEOPLE: usize = 50;
const MOST_SECONDS: i64 = 3 * 86_400;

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

pub struct Moved<'a> {
    pub zone: &'a str,
    pub start: &'a str,
    pub end: &'a str,
}

pub struct Rework<'a> {
    pub title: Option<String>,
    pub text: Option<String>,
    pub when: Option<Moved<'a>>,
    pub repeat: Option<&'a str>,
    pub guests: Option<Vec<String>>,
}

pub struct Standing {
    pub title: String,
    pub text: String,
    pub zone: String,
    pub start: String,
    pub end: String,
    pub repeat: Option<&'static str>,
    pub all_day: bool,
    pub guests: Vec<String>,
    pub others: Vec<String>,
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

fn name_of(repeat: &Repeat) -> &'static str {
    match repeat {
        Repeat::Never => "",
        Repeat::Daily => "daily",
        Repeat::Workdays => "workdays",
        Repeat::Weekly => "weekly",
        Repeat::Monthly => "monthly",
    }
}

fn gone() -> Error {
    Error::invalid("problem.noMeeting")
}

pub fn meeting(key: &str) -> Result<Standing> {
    let answer = if_there(calendar::meeting(APP, key))?;
    let found = answer.ok_or_else(|| Error::invalid("problem.noCalendar"))?;
    let found = found.ok_or_else(gone)?;
    let others = found.others.into_iter().map(|guest| {
        if guest.name.is_empty() {
            guest.address
        } else {
            guest.name
        }
    });
    Ok(Standing {
        repeat: (!found.own_rhythm).then(|| name_of(&found.now.repeat)),
        all_day: found.whole_day,
        others: others.collect(),
        title: found.now.title,
        text: found.now.text,
        zone: found.now.time_zone,
        start: found.now.start,
        end: found.now.end,
        guests: found.now.guests,
    })
}

pub fn change(key: &str, wanted: Rework<'_>) -> Result<()> {
    let changes = Changes {
        title: wanted.title,
        text: wanted.text,
        place: None,
        when: wanted.when.map(|when| calendar::Span {
            start: when.start.to_owned(),
            end: when.end.to_owned(),
            time_zone: when.zone.to_owned(),
        }),
        repeat: wanted.repeat.map(repeat_of).transpose()?,
        guests: wanted.guests,
    };
    if calendar::change(APP, key, &changes)? {
        Ok(())
    } else {
        Err(gone())
    }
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

pub fn is_there() -> Result<bool> {
    acloud::peer::is_installed("calendar")
}

pub fn between(start: Timestamp, end: Timestamp) -> Result<Option<Vec<Dated>>> {
    let found = calendar::between(APP, start.unix_seconds(), end.unix_seconds());
    Ok(if_there(found)?.map(|dates| dates.into_iter().map(read).collect()))
}

pub fn calendars() -> Result<Vec<String>> {
    Ok(if_there(calendar::calendars())?.unwrap_or_default())
}

#[data]
pub struct Asked {
    pub people: Vec<String>,
    pub start: Timestamp,
    pub end: Timestamp,
}

#[data]
pub struct TakenSpan {
    pub start: Timestamp,
    pub end: Timestamp,
    pub maybe: bool,
}

#[data]
pub struct FreeLine {
    pub person: String,
    pub known: bool,
    pub taken: Vec<TakenSpan>,
}

fn free_line(times: calendar::BusyTimes) -> FreeLine {
    let taken = times.taken.into_iter().map(|span| TakenSpan {
        start: Timestamp::from_unix_seconds(span.start),
        end: Timestamp::from_unix_seconds(span.end),
        maybe: span.is_tentative,
    });
    FreeLine {
        person: times.person,
        known: times.is_visible,
        taken: taken.collect(),
    }
}

pub fn free(me: &str, asked: Asked) -> Result<Option<Vec<FreeLine>>> {
    let (start, end) = (asked.start.unix_seconds(), asked.end.unix_seconds());
    if start >= end || end - start > MOST_SECONDS {
        return Err(Error::invalid("problem.time"));
    }
    let others = asked.people.into_iter().filter(|person| person != me);
    let people: Vec<String> = std::iter::once(me.to_owned())
        .chain(others)
        .take(MOST_PEOPLE)
        .collect();
    let found = if_there(calendar::busy(&people, start, end))?;
    Ok(found.map(|all| all.into_iter().map(free_line).collect()))
}
