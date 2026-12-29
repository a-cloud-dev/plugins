use acloud::ErrorKind;
use acloud::log;
use acloud::prelude::*;

use crate::calendar::{self, Dated, Invited, Reply};
use crate::connected;
use crate::invitation_facts::{self, Facts};
use crate::mailbox::{self, Part};
use crate::mime;
use crate::peek;
use crate::store;

const LARGEST: u64 = 128 * 1024;
const CALENDAR: &str = "text/calendar";
const APP: &str = "mail";
const CLASHES: usize = 3;
const MOST_ADDRESSES: usize = 50;

#[data]
pub struct Clash {
    pub title: String,
    pub start: Timestamp,
    pub end: Timestamp,
}

#[data]
pub struct Event {
    pub title: String,
    pub start: Timestamp,
    pub end: Timestamp,
    pub whole_day: bool,
    pub repeats: bool,
    pub place: String,
    pub organizer: String,
    pub address: String,
    pub is_guest: bool,
    pub answer: String,
    pub called_off: bool,
    pub outdated: bool,
    pub clashes: Vec<Clash>,
}

#[data]
pub struct Invitation {
    pub missing: bool,
    pub event: Option<Event>,
    pub facts: Option<Facts>,
}

fn kind(part: &Part) -> String {
    let kind = part.media_type.split(';').next().unwrap_or_default();
    kind.trim().to_lowercase()
}

fn is_calendar_file(part: &Part) -> bool {
    mime::is_calendar_file(&kind(part), &part.name)
}

pub fn among(parts: &[Part]) -> Option<u32> {
    let mut small = parts.iter().filter(|part| part.size <= LARGEST);
    let shown = small.clone().find(|part| kind(part) == CALENDAR);
    shown
        .or_else(|| small.find(|part| is_calendar_file(part)))
        .map(|part| part.index)
}

pub fn is_twin(part: &Part, parts: &[Part]) -> bool {
    let is_unnamed = kind(part) == CALENDAR && part.name == mime::INVITATION;
    let mut others = parts.iter().filter(|one| one.index != part.index);
    is_unnamed && others.any(is_calendar_file)
}

fn text(message: &str, index: u32) -> Result<String> {
    let blob = mailbox::part(message, index)?;
    let part = Part {
        index,
        name: blob.name.clone(),
        media_type: blob.media_type.clone(),
        size: blob.size,
    };
    if among(&[part]).is_none() {
        return Err(Error::not_found());
    }
    Ok(peek::decoded(&blob.read(0, LARGEST as u32)?))
}

fn clashes(found: &Invited) -> Result<Vec<Clash>> {
    if found.whole_day || found.called_off || found.outdated || found.end <= found.start {
        return Ok(Vec::new());
    }
    let dates = match calendar::between(APP, found.start, found.end) {
        Err(error) if error.kind() != ErrorKind::Internal => {
            log::info!("no other dates: {error}");
            Vec::new()
        }
        dates => dates?,
    };
    let is_same = |one: &Dated| one.start == found.start && one.title == found.title;
    let meets = |one: &Dated| one.start < found.end && one.end > found.start;
    let others = dates
        .into_iter()
        .filter(|one| !one.whole_day && meets(one) && !is_same(one));
    let shown = others.take(CLASHES).map(|one| Clash {
        title: one.title,
        start: Timestamp::from_unix_seconds(one.start),
        end: Timestamp::from_unix_seconds(one.end),
    });
    Ok(shown.collect())
}

fn event(found: Invited) -> Result<Event> {
    let clashes = clashes(&found)?;
    let answer = match found.answer {
        Some(Reply::Yes) => "yes",
        Some(Reply::Maybe) => "maybe",
        Some(Reply::No) => "no",
        None => "",
    };
    Ok(Event {
        title: found.title,
        start: Timestamp::from_unix_seconds(found.start),
        end: Timestamp::from_unix_seconds(found.end),
        whole_day: found.whole_day,
        repeats: found.repeats,
        place: found.place,
        organizer: found.organizer,
        address: found.address,
        is_guest: found.is_guest,
        answer: answer.to_owned(),
        called_off: found.called_off,
        outdated: found.outdated,
        clashes,
    })
}

fn asked(text: &str) -> Result<Invitation> {
    match calendar::invitation(text) {
        Ok(found) => Ok(Invitation {
            missing: false,
            event: found.map(event).transpose()?,
            facts: None,
        }),
        Err(error) if error.kind() == ErrorKind::Unavailable => Ok(Invitation {
            missing: true,
            event: None,
            facts: invitation_facts::read(text),
        }),
        Err(error) => Err(error),
    }
}

pub fn introduce() -> Result<()> {
    let me = acloud::me()?;
    let mut own = store::give(&me.id, &me.name)?;
    let others = connected::open(&me.id)?;
    own.extend(others.into_iter().map(|row| row.address));
    own.truncate(MOST_ADDRESSES);
    acloud::db::save()?;
    match calendar::reached_at(&own) {
        Err(error) if error.kind() != ErrorKind::Internal => {
            log::info!("the calendar does not take the addresses: {error}");
            Ok(())
        }
        told => told,
    }
}

pub fn read(message: &str, index: u32) -> Result<Invitation> {
    let text = text(message, index)?;
    introduce()?;
    asked(&text)
}

pub fn arrived(message: &str, index: u32) -> Result<()> {
    let text = text(message, index)?;
    let sender = mailbox::letter(message)?.from.address;
    introduce()?;
    match calendar::arrived(&text, &sender) {
        Err(error) if error.kind() != ErrorKind::Internal => {
            log::info!("an event was not passed on: {error}");
            Ok(())
        }
        entered => entered.map(|_| ()),
    }
}

pub fn respond(message: &str, index: u32, answer: &str) -> Result<Invitation> {
    let reply = match answer {
        "yes" => Reply::Yes,
        "maybe" => Reply::Maybe,
        "no" => Reply::No,
        _ => return Err(Error::invalid("the answer is yes, maybe or no")),
    };
    let text = text(message, index)?;
    let sender = mailbox::letter(message)?.from.address;
    introduce()?;
    calendar::respond_to(&text, &sender, reply)?;
    asked(&text)
}
