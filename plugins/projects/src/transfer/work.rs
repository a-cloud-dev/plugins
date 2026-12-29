use acloud::prelude::*;

use super::people::People;
use super::sheet::Sheet;
use crate::tables::NewWorklog;
use crate::{dates, input};

pub const MOST: usize = 1000;
const LONGEST_NOTE: usize = 500;

pub struct Work {
    person: Option<String>,
    minutes: i32,
    at: i64,
    note: String,
}

struct Entry<'a> {
    words: &'a str,
    day: &'a str,
    who: &'a str,
    minutes: i32,
}

fn entry(cell: &str) -> Option<Entry<'_>> {
    let mut parts = cell.rsplitn(4, ';').map(str::trim);
    let seconds: i32 = parts.next()?.parse().ok()?;
    let (who, day) = (parts.next()?, parts.next()?);
    (seconds > 0).then(|| Entry {
        words: parts.next().unwrap_or_default(),
        day,
        who,
        minutes: (seconds / 60).max(1),
    })
}

pub fn is_open(sheet: &Sheet, cell: &str) -> bool {
    entry(cell).is_some_and(|entry| sheet.days.is_open(entry.day))
}

pub fn who(cell: &str) -> Option<&str> {
    entry(cell).map(|entry| entry.who)
}

pub fn is_read(sheet: &Sheet, cell: &str) -> bool {
    entry(cell).is_some_and(|entry| sheet.days.is_read(entry.day))
}

fn one(sheet: &Sheet, people: &mut People, cell: &str, is_trusted: bool) -> Result<Option<Work>> {
    let Some(entry) = entry(cell) else {
        return Ok(None);
    };
    let Some(at) = sheet.days.moment(entry.day) else {
        return Ok(None);
    };
    let (words, minutes) = (entry.words, entry.minutes);
    let known = match is_trusted {
        true => people.member(entry.who)?,
        false => None,
    };
    let name = people.name(entry.who);
    let note = match &known {
        Some(_) => words.to_owned(),
        None if words.is_empty() => name.to_owned(),
        None => format!("{name}: {words}"),
    };
    Ok(Some(Work {
        person: known,
        minutes,
        at,
        note: input::within(&note, LONGEST_NOTE),
    }))
}

pub fn read(sheet: &Sheet, people: &mut People, row: usize, is_trusted: bool) -> Result<Vec<Work>> {
    let mut found = Vec::new();
    for cell in sheet.all(row, "work").take(MOST) {
        found.extend(one(sheet, people, cell, is_trusted)?);
    }
    Ok(found)
}

impl Work {
    pub fn entry(self, issue: i64, person: &str) -> NewWorklog {
        NewWorklog {
            issue_id: issue,
            user_id: self.person.unwrap_or_else(|| person.to_owned()),
            minutes: self.minutes,
            worked_on: dates::date_text(self.at),
            note: self.note,
            created_at: self.at,
        }
    }
}
