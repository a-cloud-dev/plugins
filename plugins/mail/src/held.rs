use acloud::prelude::*;

use crate::compose::{Kept, Written};
use crate::mailbox::{self, Letter};
use crate::tables::{NewWriting, Writing};

const PADDING: u64 = 2;

#[derive(Default)]
pub struct Reached {
    pub split: bool,
    pub lost: Vec<String>,
}

pub fn of(person: &str, message: &str) -> Result<Option<Writing>> {
    Writing::query()
        .filter(Writing::PERSON.eq(person.to_owned()))
        .filter(Writing::MESSAGE.eq(message.to_owned()))
        .first()
}

pub fn remember(
    person: &str,
    written: Written,
    message: &str,
    gone_at: Option<Timestamp>,
) -> Result<()> {
    if message != written.draft
        && let Some(old) = of(person, &written.draft)?
    {
        Writing::delete(old.id)?;
    }
    if let Some(same) = of(person, message)? {
        Writing::delete(same.id)?;
    }
    Writing::insert(NewWriting {
        person: person.to_owned(),
        message: message.to_owned(),
        body: Json(written.body),
        quote: Json(acloud::serde_json::to_value(written.quote)?),
        gone_at,
        line: written.line,
    })?;
    Ok(())
}

pub fn hold_on(person: &str, message: &str) -> Result<()> {
    let Some(row) = of(person, message)? else {
        return Ok(());
    };
    let gone_at = None;
    Writing { gone_at, ..row }.update().map(|_| ())
}

fn others(person: &str, line: &str) -> Result<Vec<Letter>> {
    if line.is_empty() {
        return Ok(Vec::new());
    }
    let rows = Writing::query()
        .filter(Writing::PERSON.eq(person.to_owned()))
        .filter(Writing::LINE.eq(line.to_owned()))
        .all()?;
    let mut letters = Vec::new();
    for row in rows {
        letters.extend(mailbox::still(&row.message)?);
    }
    Ok(letters)
}

pub fn newest(person: &str, draft: &str, line: &str) -> Result<String> {
    if line.is_empty() || of(person, draft)?.is_some() {
        return Ok(draft.to_owned());
    }
    let row = Writing::query()
        .filter(Writing::PERSON.eq(person.to_owned()))
        .filter(Writing::LINE.eq(line.to_owned()))
        .filter(Writing::GONE_AT.is_null())
        .order_by_desc(Writing::ID)
        .first()?;
    Ok(row.map_or_else(|| draft.to_owned(), |row| row.message))
}

fn found(letters: &[Letter], file: &Kept, taken: &[Kept]) -> Option<Kept> {
    let is_free = |one: &Kept| {
        !taken
            .iter()
            .any(|other| other.message == one.message && other.index == one.index)
    };
    let parts = letters.iter().flat_map(|letter| {
        letter.parts.iter().map(|part| Kept {
            message: letter.head.id.clone(),
            index: part.index,
            name: part.name.clone(),
            size: part.size,
        })
    });
    let mut same =
        parts.filter(|one| one.name == file.name && one.size.abs_diff(file.size) <= PADDING);
    same.find(is_free)
}

pub fn reach(person: &str, written: &mut Written) -> Result<Reached> {
    if written.line.is_empty() {
        written.line.clone_from(&written.key);
    }
    let draft = written.draft.as_str();
    if draft.is_empty() || of(person, draft)?.is_some() {
        return Ok(Reached::default());
    }
    if mailbox::still(draft)?.is_some() {
        return Ok(Reached::default());
    }
    let letters = others(person, &written.line)?;
    let (own, mut kept): (Vec<Kept>, Vec<Kept>) =
        written.kept.drain(..).partition(|one| one.message == draft);
    let mut lost = Vec::new();
    for file in own {
        match found(&letters, &file, &kept) {
            Some(file) => kept.push(file),
            None => lost.push(file.name),
        }
    }
    written.kept = kept;
    Ok(Reached { split: true, lost })
}
