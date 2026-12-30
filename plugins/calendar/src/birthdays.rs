use acloud::ErrorKind;
use acloud::prelude::*;
use chrono::DateTime;

use crate::calendars::{CalendarView, Rights};
use crate::contacts::{self, Birthday};
use crate::ical::tree::escape;
use crate::ical::{self, EventView};
use crate::words::Words;

pub const ID: &str = "birthdays";
const CONTACTS: &str = "contacts";
const COLOR: &str = "#c65a8c";

fn day(seconds: i64) -> Result<String> {
    let at = DateTime::from_timestamp(seconds, 0).ok_or_else(|| Error::invalid("no such day"))?;
    Ok(at.format("%Y-%m-%d").to_string())
}

fn asked(from: i64, to: i64) -> Result<Vec<Birthday>> {
    if !acloud::peer::is_installed(CONTACTS)? {
        return Ok(Vec::new());
    }
    acloud::db::save()?;
    contacts::birthdays(&day(from)?, &day(to)?).or_else(|why| {
        if !matches!(why.kind(), ErrorKind::Unavailable | ErrorKind::Denied) {
            acloud::log::warn!("contacts gave no birthdays: {}", why.message());
        }
        Ok(Vec::new())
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

pub fn events(from: i64, to: i64) -> Result<Vec<EventView>> {
    let found = asked(from, to - 1)?;
    if found.is_empty() {
        return Ok(Vec::new());
    }
    let (words, cloud) = (words()?, acloud::cloud_address()?);
    found
        .iter()
        .map(|one| ical::view(&written(one, words, &cloud), ID))
        .collect()
}

const SEARCHED: i64 = 366 * 86_400;

pub fn coming() -> Result<Vec<EventView>> {
    let today = acloud::Timestamp::now().unix_seconds();
    events(today, today + SEARCHED)
}
