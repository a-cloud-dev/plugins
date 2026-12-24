use std::collections::BTreeMap;

use acloud::db;
use acloud::prelude::*;

use super::round::{Head, by_uri};
use super::rows::{self, NewSheet, Spot};
use super::write::MOST_SHEETS;
use super::{Right, Shelf, read};
use crate::vcard;

pub const LARGEST_CARD: usize = 1_000_000;

#[derive(Debug)]
pub enum Fault {
    Missing,
    Denied(&'static str),
    Changed,
    Exists,
    UidTaken(String),
    Full(&'static str),
    TooLarge,
    Invalid(&'static str),
    Platform(Error),
}

pub type Outcome<T> = Result<T, Fault>;

pub enum Condition {
    None,
    Present,
    Absent,
    Etag(String),
}

pub struct Kept {
    pub etag: String,
    pub is_new: bool,
    pub is_as_sent: bool,
}

pub struct Transfer<'a> {
    pub from: &'a Shelf,
    pub uri: &'a str,
    pub to: &'a Shelf,
    pub new_uri: &'a str,
    pub is_move: bool,
    pub may_replace: bool,
}

struct Incoming {
    uid: String,
    private: bool,
    data: String,
    is_as_sent: bool,
}

struct Desk {
    turns: BTreeMap<Id, (i64, i64)>,
    now: Timestamp,
}

impl From<Error> for Fault {
    fn from(error: Error) -> Self {
        Self::Platform(error)
    }
}

impl From<Fault> for Error {
    fn from(fault: Fault) -> Self {
        let conflict = |reason| Self::new(acloud::ErrorKind::Conflict, reason);
        match fault {
            Fault::Missing => Self::not_found(),
            Fault::Denied(_) => Self::denied(),
            Fault::Changed => conflict("changed by someone else"),
            Fault::Exists | Fault::UidTaken(_) => conflict("this name is taken"),
            Fault::Full(reason) | Fault::Invalid(reason) => Self::invalid(reason),
            Fault::TooLarge => Self::invalid("this contact is too large"),
            Fault::Platform(error) => error,
        }
    }
}

fn whole<T>(work: impl FnOnce() -> Outcome<T>) -> Outcome<T> {
    let mut fault = None;
    let done = db::attempt(|| {
        work().map_err(|found| {
            fault = Some(found);
            Error::internal("undone")
        })
    });
    let done = done.map_err(|error| fault.unwrap_or(Fault::Platform(error)))?;
    db::save()?;
    Ok(done)
}

impl Incoming {
    fn read(data: String) -> Outcome<Self> {
        if data.len() > LARGEST_CARD {
            return Err(Fault::TooLarge);
        }
        let unknown = Fault::Invalid("this is not a vCard");
        if data.contains('\0') {
            return Err(unknown);
        }
        let Ok(mut node) = vcard::parse(&data) else {
            return Err(unknown);
        };
        let private = vcard::is_private(&node);
        let uid = vcard::first_text(&node, "UID");
        if !uid.trim().is_empty() {
            return Ok(Self {
                uid,
                private,
                data,
                is_as_sent: true,
            });
        }
        let uid = Uuid::random().to_string();
        vcard::set_uid(&mut node, &uid);
        Ok(Self {
            uid,
            private,
            data: node.render(),
            is_as_sent: false,
        })
    }
}

fn writable(shelf: &Shelf) -> Outcome<()> {
    if shelf.right >= Right::Edit {
        return Ok(());
    }
    Err(Fault::Denied("This address book can only be read"))
}

fn guard(shelf: &Shelf, old: Option<&Head>, condition: &Condition) -> Outcome<()> {
    if old.is_some_and(|old| old.private && shelf.right != Right::Owner) {
        return Err(Fault::Denied("Only the owner changes a private contact"));
    }
    let is_met = match (condition, old) {
        (Condition::None, _) | (Condition::Present, Some(_)) | (Condition::Absent, None) => true,
        (Condition::Etag(etag), Some(old)) => old.etag == *etag,
        _ => false,
    };
    if is_met { Ok(()) } else { Err(Fault::Changed) }
}

impl Desk {
    fn open(shelves: &[&Shelf]) -> Outcome<Self> {
        let turns = rows::lock(shelves.iter().map(|shelf| shelf.key).collect())?;
        Ok(Self {
            turns,
            now: Timestamp::now(),
        })
    }

    fn next(&mut self, shelf: &Shelf, more: i64) -> Outcome<i64> {
        let (turn, sheets) = self.turns.get_mut(&shelf.key).ok_or(Fault::Missing)?;
        *turn += 1;
        *sheets += more;
        if more > 0 && *sheets > MOST_SHEETS {
            return Err(Fault::Full("an address book has at most 50,000 contacts"));
        }
        Ok(*turn)
    }

    fn trace(&mut self, shelf: &Shelf, old: &Head, more: i64) -> Outcome<Vec<Spot>> {
        let gone = vec![Spot {
            sheet: old.sheet,
            book: shelf.key,
            turn: self.next(shelf, more)?,
            etag: String::new(),
        }];
        rows::trace(&gone)?;
        Ok(gone)
    }

    fn take_out(&mut self, shelf: &Shelf, old: &Head) -> Outcome<()> {
        let gone = self.trace(shelf, old, -1)?;
        Ok(rows::delete(&gone, &[])?)
    }

    fn store(
        &mut self,
        shelf: &Shelf,
        uri: &str,
        old: Option<&Head>,
        card: Incoming,
    ) -> Outcome<Kept> {
        let sheet = old.map(|old| old.sheet);
        let key = (shelf.key, card.uid);
        let held = rows::kept(std::slice::from_ref(&key))?;
        if held.values().any(|other| other.sheet != sheet) {
            return Err(Fault::UidTaken(key.1));
        }
        if let Some(old) = old.filter(|old| old.uid != key.1) {
            self.trace(shelf, old, 0)?;
        }
        let turn = self.next(shelf, i64::from(old.is_none()))?;
        let etag = rows::etag(shelf.key, turn, &key.1, self.now);
        let written = NewSheet {
            sheet,
            book: shelf.key,
            uri: Some(uri.to_owned()),
            uid: key.1,
            etag: etag.clone(),
            private: card.private,
            data: card.data,
            turn,
        };
        rows::put(vec![written], self.now)?;
        Ok(Kept {
            etag,
            is_new: old.is_none(),
            is_as_sent: card.is_as_sent,
        })
    }
}

fn at(shelf: &Shelf, uri: &str) -> Outcome<Option<Head>> {
    Ok(by_uri(shelf, &[uri.to_owned()])?.pop())
}

pub fn put(shelf: &Shelf, uri: &str, data: String, condition: &Condition) -> Outcome<Kept> {
    writable(shelf)?;
    let card = Incoming::read(data)?;
    whole(|| {
        let mut desk = Desk::open(&[shelf])?;
        let old = at(shelf, uri)?;
        guard(shelf, old.as_ref(), condition)?;
        let kept = desk.store(shelf, uri, old.as_ref(), card)?;
        rows::advance(&desk.turns)?;
        Ok(kept)
    })
}

pub fn remove(shelf: &Shelf, uri: &str, condition: &Condition) -> Outcome<()> {
    writable(shelf)?;
    whole(|| {
        let mut desk = Desk::open(&[shelf])?;
        let old = at(shelf, uri)?.ok_or(Fault::Missing)?;
        guard(shelf, Some(&old), condition)?;
        desk.take_out(shelf, &old)?;
        Ok(rows::advance(&desk.turns)?)
    })
}

pub fn transfer(wanted: &Transfer<'_>) -> Outcome<Kept> {
    let Transfer { from, to, .. } = wanted;
    writable(to)?;
    if wanted.is_move {
        writable(from)?;
    }
    if from.key == to.key && wanted.uri == wanted.new_uri {
        return Err(Fault::Denied("The source and the destination are the same"));
    }
    whole(|| {
        let mut desk = Desk::open(&[from, to])?;
        let source = at(from, wanted.uri)?.ok_or(Fault::Missing)?;
        guard(from, Some(&source), &Condition::None)?;
        let old = at(to, wanted.new_uri)?;
        if old.is_some() && !wanted.may_replace {
            return Err(Fault::Changed);
        }
        guard(to, old.as_ref(), &Condition::None)?;
        let mut held = read(vec![source])?;
        let (source, data) = held.pop().ok_or(Fault::Missing)?;
        if wanted.is_move {
            desk.take_out(from, &source)?;
        }
        let card = Incoming::read(data)?;
        let kept = desk.store(to, wanted.new_uri, old.as_ref(), card)?;
        rows::advance(&desk.turns)?;
        Ok(kept)
    })
}
