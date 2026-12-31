use acloud::ErrorKind;
use acloud::prelude::*;
use chrono::DateTime;

use crate::calendars::{CalendarView, Rights};
use crate::contacts::{self, Birthday, BirthdayPage};
use crate::ical::tree::escape;
use crate::ical::{self, EventView};
use crate::room::Room;
use crate::words::Words;

pub const ID: &str = "birthdays";
const CONTACTS: &str = "contacts";
const MARK: &str = "born";
const COLOR: &str = "#c65a8c";

#[derive(Default)]
pub struct Place {
    seen: usize,
    next: Option<String>,
}

impl Place {
    pub fn read(after: Option<&str>) -> Option<Self> {
        let Some(after) = after else {
            return Some(Self::default());
        };
        let (seen, next) = after.strip_prefix(MARK)?.split_once('-')?;
        Some(Self {
            seen: seen.parse().ok()?,
            next: (!next.is_empty()).then(|| next.to_owned()),
        })
    }

    pub fn write(&self) -> String {
        format!(
            "{MARK}{}-{}",
            self.seen,
            self.next.as_deref().unwrap_or_default()
        )
    }
}

#[derive(Default)]
pub struct Born {
    pub events: Vec<EventView>,
    pub next: Option<Place>,
}

fn day(seconds: i64) -> Result<String> {
    let at = DateTime::from_timestamp(seconds, 0).ok_or_else(|| Error::invalid("no such day"))?;
    Ok(at.format("%Y-%m-%d").to_string())
}

fn asked((from, to): (i64, i64), next: Option<&str>) -> Result<BirthdayPage> {
    let nobody = BirthdayPage {
        birthdays: Vec::new(),
        next: None,
    };
    if !acloud::peer::is_installed(CONTACTS)? {
        return Ok(nobody);
    }
    acloud::db::save()?;
    contacts::birthdays_from(&day(from)?, &day(to - 1)?, next).or_else(|why| {
        if !matches!(why.kind(), ErrorKind::Unavailable | ErrorKind::Denied) {
            acloud::log::warn!("contacts gave no birthdays: {}", why.message());
        }
        Ok(nobody)
    })
}

fn words() -> Result<&'static Words> {
    Ok(Words::of(me()?.language.as_deref()))
}

fn way(one: &Birthday, words: &Words, cloud: &str) -> String {
    if !cloud.starts_with("https://") {
        return String::new();
    }
    format!(
        "ATTACH;FILENAME={}:{cloud}/apps/contacts/c/{}\r\n",
        words.open_contact, one.contact
    )
}

fn written(one: &Birthday, words: &Words, cloud: &str) -> String {
    let date = one.date.replace('-', "");
    let told = one.age.map_or_else(String::new, |age| {
        format!("DESCRIPTION:{}\r\n", words.age(age))
    });
    format!(
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:birthday-{}-{date}\r\n\
         DTSTART;VALUE=DATE:{date}\r\nTRANSP:TRANSPARENT\r\nSUMMARY:{}\r\n{told}{}\
         END:VEVENT\r\nEND:VCALENDAR\r\n",
        one.contact,
        escape(&words.birthday(&one.name)),
        way(one, words, cloud)
    )
}

pub fn calendar(hidden: &[String]) -> Result<Option<CalendarView>> {
    if !acloud::peer::is_installed(CONTACTS)? {
        return Ok(None);
    }
    Ok(Some(CalendarView {
        id: ID.to_owned(),
        name: words()?.birthdays.to_owned(),
        color: COLOR.to_owned(),
        kind: ID.to_owned(),
        rights: Rights {
            may_read_free_busy: true,
            may_read_items: true,
            may_write_all: false,
            may_write_own: false,
            may_update_private: false,
            may_rsvp: false,
            may_admin: false,
            may_delete: false,
        },
        is_default: false,
        is_visible: !hidden.iter().any(|id| id == ID),
        holds_events: true,
        owner: None,
        leavable: false,
        time_zone: None,
        feed: None,
    }))
}

fn viewed(found: &[Birthday]) -> Result<Vec<EventView>> {
    if found.is_empty() {
        return Ok(Vec::new());
    }
    let (words, cloud) = (words()?, acloud::cloud_address()?);
    found
        .iter()
        .map(|one| ical::view(&written(one, words, &cloud), ID))
        .collect()
}

pub fn events(span: (i64, i64), place: &Place, room: &mut Room) -> Result<Born> {
    let page = asked(span, place.next.as_deref())?;
    let rest = page.birthdays.get(place.seen..).unwrap_or_default();
    let mut born = Born::default();
    for view in viewed(rest)? {
        if !room.takes(&view)? && !born.events.is_empty() {
            born.next = Some(Place {
                seen: place.seen + born.events.len(),
                next: place.next.clone(),
            });
            return Ok(born);
        }
        born.events.push(view);
    }
    born.next = page.next.map(|next| Place {
        seen: 0,
        next: Some(next),
    });
    Ok(born)
}

const SEARCHED: i64 = 366 * 86_400;

pub fn coming() -> Result<Vec<EventView>> {
    let today = acloud::Timestamp::now().unix_seconds();
    let (mut found, mut next) = (Vec::new(), None);
    loop {
        let page = asked((today, today + SEARCHED), next.as_deref())?;
        found.extend(viewed(&page.birthdays)?);
        next = page.next;
        if next.is_none() {
            return Ok(found);
        }
    }
}
