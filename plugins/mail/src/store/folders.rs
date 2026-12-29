use acloud::db::statement;
use acloud::prelude::*;

use super::shift;
use super::tables::{NewShelf, Shelf};
use super::turn::Turn;

pub const INBOX: &str = "inbox";
pub const JUNK: &str = "spam";
pub const TRASH: &str = "trash";
pub const ARCHIVE: &str = "archive";
pub const DRAFTS: &str = "drafts";
pub const SENT: &str = "sent";
pub const OWN: &str = "folder";
const FIRST: [(&str, &str); 6] = [
    ("INBOX", INBOX),
    ("Drafts", DRAFTS),
    ("Sent", SENT),
    ("Archive", ARCHIVE),
    ("Junk", JUNK),
    ("Trash", TRASH),
];
const MOST: usize = 500;
const LONGEST_NAME: usize = 255;
const AT_ONCE: i64 = 500;

pub struct Box(pub Vec<Shelf>);

pub fn waiting(person: &str) -> Result<u32> {
    let shelves = Box::load(person)?;
    let inbox = shelves.of_kind(INBOX);
    let unread = inbox.map_or(0, |inbox| inbox.unread);
    Ok(u32::try_from(unread).unwrap_or(u32::MAX))
}

fn validity() -> i64 {
    Timestamp::now().unix_micros() / 1_000_000
}

fn insert(turn: &Turn, name: &str, kind: &str) -> Result<Shelf> {
    Shelf::insert(NewShelf {
        person: turn.person.clone(),
        name: name.to_owned(),
        kind: kind.to_owned(),
        validity: validity(),
        next_uid: 1,
        seq: turn.seq,
        total: 0,
        unread: 0,
    })
}

impl Box {
    pub fn load(person: &str) -> Result<Self> {
        let found = Shelf::query()
            .filter(Shelf::PERSON.eq(person.to_owned()))
            .order_by("id")
            .all()?;
        Ok(Self(found))
    }

    pub fn open(person: &str) -> Result<Self> {
        let found = Self::load(person)?;
        if !found.0.is_empty() {
            return Ok(found);
        }
        let turn = Turn::take(person)?;
        let found = Self::load(person)?;
        if !found.0.is_empty() {
            return Ok(found);
        }
        for (name, kind) in FIRST {
            insert(&turn, name, kind)?;
        }
        Self::load(person)
    }

    pub fn of_kind(&self, kind: &str) -> Option<&Shelf> {
        self.0.iter().find(|one| one.kind == kind)
    }
}

pub fn of_kind(person: &str, kind: &str) -> Result<Shelf> {
    let all = Box::open(person)?;
    let found = all.0.into_iter().find(|one| one.kind == kind);
    found.ok_or_else(Error::not_found)
}

pub fn find(person: &str, id: i64) -> Result<Shelf> {
    let found = Shelf::query()
        .filter(Shelf::ID.eq(id))
        .filter(Shelf::PERSON.eq(person.to_owned()))
        .first()?;
    found.ok_or_else(Error::not_found)
}

fn checked(all: &[Shelf], id: i64, name: &str) -> Result<String> {
    let name = name.trim();
    let is_usable = !name.is_empty()
        && name.len() <= LONGEST_NAME
        && !name.contains(|c: char| c.is_control())
        && name.split('/').all(|part| !part.trim().is_empty());
    if !is_usable {
        return Err(Error::invalid("this name cannot be used for a folder"));
    }
    let is_taken = |one: &Shelf| i64::from(one.id) != id && one.name.eq_ignore_ascii_case(name);
    if all.iter().any(is_taken) {
        return Err(Error::conflict("there is already a folder with this name"));
    }
    Ok(name.to_owned())
}

pub fn create(person: &str, name: &str) -> Result<Shelf> {
    let turn = Turn::take(person)?;
    let all = Box::open(person)?;
    if all.0.len() >= MOST {
        return Err(Error::invalid("these are the most folders one can have"));
    }
    let name = checked(&all.0, 0, name)?;
    insert(&turn, &name, OWN)
}

fn own(all: &Box, id: i64) -> Result<&Shelf> {
    let found = all.0.iter().find(|one| i64::from(one.id) == id);
    let found = found.ok_or_else(Error::not_found)?;
    match found.kind == OWN {
        true => Ok(found),
        false => Err(Error::invalid("this folder belongs to every mailbox")),
    }
}

pub fn rename(person: &str, id: i64, name: &str) -> Result<()> {
    Turn::take(person)?;
    let all = Box::open(person)?;
    let folder = own(&all, id)?;
    let name = checked(&all.0, id, name)?;
    let inside = format!("{}/", folder.name);
    for one in &all.0 {
        let new = match one.name.strip_prefix(&inside) {
            Some(rest) => format!("{name}/{rest}"),
            None if one.id == folder.id => name.clone(),
            None => continue,
        };
        statement("UPDATE shelf SET name = $2 WHERE id = $1")
            .bind(i64::from(one.id))
            .bind(new)
            .execute()?;
    }
    Ok(())
}

pub fn remove(person: &str, id: i64) -> Result<()> {
    let turn = Turn::take(person)?;
    let all = Box::open(person)?;
    own(&all, id)?;
    let trash = all.of_kind(TRASH).ok_or_else(Error::not_found)?.id;
    loop {
        let some = statement("SELECT letter FROM slot WHERE folder = $1 ORDER BY id LIMIT $2")
            .bind(id)
            .bind(AT_ONCE)
            .rows::<(i64,)>()?;
        if some.is_empty() {
            break;
        }
        let letters: Vec<i64> = some.into_iter().map(|(letter,)| letter).collect();
        shift::leave(&turn, &letters, id, trash.into())?;
    }
    Shelf::delete(id.into())
}
