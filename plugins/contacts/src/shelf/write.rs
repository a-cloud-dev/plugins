use std::collections::BTreeMap;

use super::put::Wanted;
use super::rows::{self, Kept, Spot};
use super::work::Work;
use super::{Right, Shelf};
use crate::journal::Step;
use crate::language::refuse;
use crate::record::{self, Place};
use crate::text::MOST_INDEXED;
use crate::vcard;
use acloud::prelude::*;

const MOST_BYTES: usize = 700 * 1024;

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

    pub fn apply(self, step: &Step) -> Result<()> {
        let shelves = super::readable()?;
        let (mut portion, mut bytes) = (Vec::new(), 0);
        for change in self.0 {
            let size = change.size();
            if bytes + size > MOST_BYTES && !portion.is_empty() {
                write(&shelves, std::mem::take(&mut portion), step)?;
                bytes = 0;
            }
            bytes += size;
            portion.push(change);
        }
        write(&shelves, portion, step)
    }
}

struct Writing<'a> {
    shelves: &'a [Shelf],
    held: BTreeMap<Key, Kept>,
    work: Work,
}

fn write(shelves: &[Shelf], changes: Vec<Change>, step: &Step) -> Result<()> {
    if changes.is_empty() {
        return Ok(());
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
        work: Work::open(keys.iter().map(|(shelf, _)| *shelf).collect())?,
        held: rows::kept(&keys)?,
    };
    for change in changes {
        writing.take(change)?;
    }
    writing.work.settle(step)?;
    acloud::db::save()
}

fn writable(shelves: &[Shelf], id: Id) -> Result<&Shelf> {
    let shelf = shelves.iter().find(|shelf| shelf.key == id);
    let shelf = shelf.ok_or_else(Error::not_found)?;
    shelf.require(Right::Edit)?;
    Ok(shelf)
}

impl Writing<'_> {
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

    fn put(&mut self, card: Option<Id>, (book, uid): Key, data: String) -> Result<()> {
        let node = vcard::parse(&data).map_err(|_| Error::invalid("this is not a vCard"))?;
        if vcard::first_text(&node, "UID") != uid {
            return Err(Error::invalid("the UID of the card is another one"));
        }
        if uid.len() > MOST_INDEXED {
            return Err(Error::invalid("the UID of the card is too long"));
        }
        let turn = self.work.next(book, i64::from(card.is_none()))?;
        let place = Place {
            book,
            etag: rows::etag(book, turn, &uid, self.work.now),
            uid,
            turn,
            now: self.work.now,
        };
        let new = record::read(place, node, data)?;
        if new.private && !writable(self.shelves, book)?.takes_private() {
            return Err(refuse(
                "This address book belongs to nobody, so it takes no private contacts",
                "Dieses Adressbuch gehört niemandem und nimmt deshalb keine privaten Kontakte auf",
            ));
        }
        self.work.put.push(Wanted {
            card,
            uri: None,
            new,
        });
        Ok(())
    }

    fn add(&mut self, key: Key, data: String) -> Result<()> {
        if self.held.contains_key(&key) {
            return Err(conflict());
        }
        let kept = Kept {
            card: None,
            etag: String::new(),
            private: false,
        };
        self.held.insert(key.clone(), kept);
        self.put(None, key, data)
    }

    fn relocate(&mut self, version: &Version, to: &str) -> Result<()> {
        let (to, _) = key(to, &version.uid)?;
        let (shelf, kept) = self.old(version)?;
        let (from, into) = (writable(self.shelves, shelf)?, writable(self.shelves, to)?);
        if from.owner != into.owner || shelf == to {
            return Err(Error::invalid(
                "move between two address books of one owner",
            ));
        }
        if self.held.contains_key(&(to, version.uid.clone())) {
            return Err(conflict());
        }
        let card = kept.card.ok_or_else(conflict)?;
        let left = self.work.next(shelf, -1)?;
        self.work.renamed.push(Spot::gone(card, shelf, left));
        let turn = self.work.next(to, 1)?;
        self.work.moved.push(Spot {
            card,
            book: to,
            turn,
            etag: rows::etag(to, turn, &version.uid, self.work.now),
        });
        Ok(())
    }

    fn take(&mut self, change: Change) -> Result<()> {
        match change {
            Change::Add(shelf, uid, data) => self.add(key(&shelf, &uid)?, data),
            Change::Replace(version, data) => {
                let (shelf, kept) = self.old(&version)?;
                let card = kept.card.ok_or_else(conflict)?;
                self.put(Some(card), (shelf, version.uid), data)
            }
            Change::Remove(version) => {
                let (shelf, kept) = self.old(&version)?;
                Ok(self.work.leave(shelf, kept.card.ok_or_else(conflict)?)?)
            }
            Change::Move(version, to) => self.relocate(&version, &to),
        }
    }
}
