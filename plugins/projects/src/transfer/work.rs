use acloud::prelude::*;

use super::people::People;
use super::sheet::{self, Sheet};
use crate::tables::NewWorklog;
use crate::{access, dates, input};

const MOST: usize = 200;
const LONGEST_NOTE: usize = 500;

pub struct Work {
    person: String,
    minutes: i32,
    at: i64,
    note: String,
}

fn one(people: &mut People, cell: &str, is_trusted: bool) -> Result<Option<Work>> {
    let mut parts = cell.rsplitn(4, ';');
    let (Some(seconds), Some(who), Some(at)) = (parts.next(), parts.next(), parts.next()) else {
        return Ok(None);
    };
    let words = parts.next().unwrap_or_default().trim();
    let minutes = seconds.trim().parse::<i32>().unwrap_or(0) / 60;
    let Some(at) = sheet::moment(at.trim()).filter(|_| minutes > 0) else {
        return Ok(None);
    };
    let known = match is_trusted {
        true => people.member(who.trim())?,
        false => None,
    };
    let name = people.name(who.trim());
    let note = match &known {
        Some(_) => words.to_owned(),
        None if words.is_empty() => name.to_owned(),
        None => format!("{name}: {words}"),
    };
    Ok(Some(Work {
        person: known.unwrap_or_else(access::person),
        minutes,
        at,
        note: input::within(&note, LONGEST_NOTE),
    }))
}

pub fn read(sheet: &Sheet, people: &mut People, row: usize, is_trusted: bool) -> Result<Vec<Work>> {
    let mut found = Vec::new();
    for cell in sheet.all(row, "work").take(MOST) {
        found.extend(one(people, cell, is_trusted)?);
    }
    Ok(found)
}

impl Work {
    pub fn entry(self, issue: i64) -> NewWorklog {
        NewWorklog {
            issue_id: issue,
            user_id: self.person,
            minutes: self.minutes,
            worked_on: dates::date_text(self.at),
            note: self.note,
            created_at: self.at,
        }
    }
}
