use std::collections::BTreeMap;

use super::rows::{self, Kept, NewSheet, Spot};
use super::{Right, Shelf};
use crate::vcard;
use acloud::prelude::*;

const MOST_BYTES: usize = 700 * 1024;
pub(super) const MOST_SHEETS: i64 = 50_000;

pub struct Version {
    pub shelf: String,
    pub uid: String,
    pub etag: String,
}

enum Change {
    Add(String, String, String),
    Replace(Version, String),
    Remove(Version),
    Move(Version, String),
}

#[derive(Default)]
pub struct Changes(Vec<Change>);

pub type Written = BTreeMap<(String, String), Option<String>>;
type Key = (Id, String);

fn conflict() -> Error {
    Error::new(acloud::ErrorKind::Conflict, "changed by someone else")
}

fn key(shelf: &str, uid: &str) -> Result<Key> {
    let shelf = shelf.parse().map_err(|_| Error::not_found())?;
    Ok((shelf, uid.to_owned()))
}

impl Change {
    fn size(&self) -> usize {
        match self {
            Self::Add(_, _, data) | Self::Replace(_, data) => data.len(),
            Self::Remove(_) | Self::Move(..) => 0,
        }
    }

    fn keys(&self) -> Result<Vec<Key>> {
        Ok(match self {
            Self::Add(shelf, uid, _) => vec![key(shelf, uid)?],
            Self::Replace(version, _) | Self::Remove(version) => vec![version.key()?],
            Self::Move(version, to) => vec![version.key()?, key(to, &version.uid)?],
        })
    }
}

impl Version {
    fn key(&self) -> Result<Key> {
        key(&self.shelf, &self.uid)
    }
}

impl Changes {
    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn add(&mut self, shelf: &str, uid: &str, data: String) {
        let change = Change::Add(shelf.to_owned(), uid.to_owned(), data);
        self.0.push(change);
    }

    pub fn replace(&mut self, version: Version, data: String) {
        self.0.push(Change::Replace(version, data));
    }

    pub fn remove(&mut self, version: Version) {
        self.0.push(Change::Remove(version));
    }

    pub fn relocate(&mut self, version: Version, to: &str) {
        self.0.push(Change::Move(version, to.to_owned()));
    }

    pub fn apply(self) -> Result<Written> {
        let mut written = Written::new();
        let shelves = super::readable()?;
        let (mut portion, mut bytes) = (Vec::new(), 0);
        for change in self.0 {
            let size = change.size();
            if bytes + size > MOST_BYTES && !portion.is_empty() {
                written.extend(write(&shelves, std::mem::take(&mut portion))?);
                bytes = 0;
            }
            bytes += size;
            portion.push(change);
        }
        written.extend(write(&shelves, portion)?);
        Ok(written)
    }
}

struct Writing<'a> {
    shelves: &'a [Shelf],
    held: BTreeMap<Key, Kept>,
    turns: BTreeMap<Id, (i64, i64)>,
    written: Written,
    gone: Vec<Spot>,
    moved: Vec<Spot>,
    put: Vec<NewSheet>,
    now: Timestamp,
}

fn write(shelves: &[Shelf], changes: Vec<Change>) -> Result<Written> {
    if changes.is_empty() {
        return Ok(Written::new());
    }
    let mut keys = Vec::new();
    for change in &changes {
        keys.extend(change.keys()?);
    }
    for (shelf, _) in &keys {
        writable(shelves, *shelf)?;
    }
    let mut writing = Writing {
        shelves,
        turns: rows::lock(keys.iter().map(|(shelf, _)| *shelf).collect())?,
        held: rows::kept(&keys)?,
        written: Written::new(),
        gone: Vec::new(),
        moved: Vec::new(),
        put: Vec::new(),
        now: Timestamp::now(),
    };
    for change in changes {
        writing.take(change)?;
    }
    writing.finish()
}

fn writable(shelves: &[Shelf], id: Id) -> Result<&Shelf> {
    let shelf = shelves.iter().find(|shelf| shelf.key == id);
    let shelf = shelf.ok_or_else(Error::not_found)?;
    shelf.require(Right::Edit)?;
    Ok(shelf)
}

fn read(uid: &str, data: &str) -> Result<bool> {
    let node = vcard::parse(data).map_err(|_| Error::invalid("this is not a vCard"))?;
    if vcard::first_text(&node, "UID") != uid {
        return Err(Error::invalid("the UID of the card is another one"));
    }
    Ok(vcard::is_private(&node))
}

impl Writing<'_> {
    fn next(&mut self, shelf: Id, more: i64) -> Result<i64> {
        let (turn, sheets) = self.turns.get_mut(&shelf).ok_or_else(Error::not_found)?;
        *turn += 1;
        *sheets += more;
        if more > 0 && *sheets > MOST_SHEETS {
            return Err(Error::invalid(
                "an address book has at most 50,000 contacts",
            ));
        }
        Ok(*turn)
    }

    fn old(&mut self, version: &Version) -> Result<(Id, Kept)> {
        let key = version.key()?;
        let kept = self.held.remove(&key).ok_or_else(conflict)?;
        if kept.etag != version.etag {
            return Err(conflict());
        }
        let shelf = writable(self.shelves, key.0)?;
        if kept.private && shelf.right != Right::Owner {
            return Err(Error::denied());
        }
        Ok((key.0, kept))
    }

    fn say(&mut self, shelf: Id, uid: &str, etag: Option<String>) {
        let key = (shelf.to_string(), uid.to_owned());
        self.written.insert(key, etag);
    }

    fn add(&mut self, shelf: Id, uid: String, data: String) -> Result<()> {
        if self.held.contains_key(&(shelf, uid.clone())) {
            return Err(conflict());
        }
        let private = read(&uid, &data)?;
        let turn = self.next(shelf, 1)?;
        let etag = rows::etag(shelf, turn, &uid, self.now);
        let kept = Kept {
            sheet: None,
            etag: etag.clone(),
            private,
        };
        self.held.insert((shelf, uid.clone()), kept);
        self.say(shelf, &uid, Some(etag.clone()));
        self.put.push(NewSheet {
            sheet: None,
            book: shelf,
            uri: None,
            uid,
            etag,
            private,
            data,
            turn,
        });
        Ok(())
    }

    fn replace(&mut self, version: &Version, data: String) -> Result<()> {
        let private = read(&version.uid, &data)?;
        let (shelf, kept) = self.old(version)?;
        let turn = self.next(shelf, 0)?;
        let etag = rows::etag(shelf, turn, &version.uid, self.now);
        self.say(shelf, &version.uid, Some(etag.clone()));
        self.put.push(NewSheet {
            sheet: Some(kept.sheet.ok_or_else(conflict)?),
            book: shelf,
            uri: None,
            uid: version.uid.clone(),
            etag,
            private,
            data,
            turn,
        });
        Ok(())
    }

    fn take(&mut self, change: Change) -> Result<()> {
        match change {
            Change::Add(shelf, uid, data) => {
                let (shelf, uid) = key(&shelf, &uid)?;
                self.add(shelf, uid, data)
            }
            Change::Replace(version, data) => self.replace(&version, data),
            Change::Remove(version) => {
                let (shelf, kept) = self.old(&version)?;
                self.leave(shelf, &version.uid, &kept)
            }
            Change::Move(version, to) => {
                let (to, _) = key(&to, &version.uid)?;
                let (shelf, kept) = self.old(&version)?;
                let (from, into) = (writable(self.shelves, shelf)?, writable(self.shelves, to)?);
                if from.owner != into.owner || shelf == to {
                    return Err(Error::invalid(
                        "move between two address books of one owner",
                    ));
                }
                if self.held.contains_key(&(to, version.uid.clone())) {
                    return Err(conflict());
                }
                self.leave(shelf, &version.uid, &kept)?;
                let turn = self.next(to, 1)?;
                let etag = rows::etag(to, turn, &version.uid, self.now);
                self.say(to, &version.uid, Some(etag.clone()));
                self.moved.push(Spot {
                    sheet: kept.sheet.ok_or_else(conflict)?,
                    book: to,
                    turn,
                    etag,
                });
                Ok(())
            }
        }
    }

    fn leave(&mut self, shelf: Id, uid: &str, kept: &Kept) -> Result<()> {
        let turn = self.next(shelf, -1)?;
        self.say(shelf, uid, None);
        self.gone.push(Spot {
            sheet: kept.sheet.ok_or_else(conflict)?,
            book: shelf,
            turn,
            etag: String::new(),
        });
        Ok(())
    }

    fn finish(self) -> Result<Written> {
        let moved: Vec<Id> = self.moved.iter().map(|spot| spot.sheet).collect();
        rows::trace(&self.gone)?;
        rows::delete(&self.gone, &moved)?;
        rows::relocate(&self.moved)?;
        rows::put(self.put, self.now)?;
        rows::advance(&self.turns)?;
        acloud::db::save()?;
        Ok(self.written)
    }
}
