use acloud::db;
use acloud::prelude::*;

use super::put::Wanted;
use super::round::{Head, by_uri};
use super::rows::{self, Spot};
use super::work::Work;
use super::{Right, Shelf, read};
use crate::journal::Step;
use crate::record::{self, Place};
use crate::text::MOST_INDEXED;
use crate::vcard::{self, Node};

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

pub use acloud_dav::When as Condition;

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
    node: Node,
    data: String,
    is_as_sent: bool,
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
        let uid = vcard::first_text(&node, "UID");
        if uid.len() > MOST_INDEXED {
            return Err(Fault::Invalid("the UID of the card is too long"));
        }
        if !uid.trim().is_empty() {
            return Ok(Self {
                uid,
                node,
                data,
                is_as_sent: true,
            });
        }
        let uid = Uuid::random().to_string();
        vcard::set_uid(&mut node, &uid);
        Ok(Self {
            uid,
            data: node.render(),
            node,
            is_as_sent: false,
        })
    }
}

const PRIVATE_BEFORE: &str = "SELECT text FROM (
       SELECT left(c.data, c.picture_at) || substr(c.data, c.picture_at + c.picture_size + 1)
         AS text, 0 AS place
       FROM card c JOIN address_book b ON b.id = c.book
       WHERE b.owner = $1 AND c.uid = $2 AND c.private
       UNION ALL
       (SELECT CASE WHEN h.kind = 'removed' AND h.scope < 0 THEN h.before END, 1
        FROM change h WHERE h.uid = $2 AND h.scope = ANY(ARRAY(
          SELECT unnest(ARRAY[id, -id]) FROM address_book WHERE owner = $1))
        ORDER BY h.id DESC LIMIT 1)) AS known
     WHERE text IS NOT NULL ORDER BY place LIMIT 1";

fn private_elsewhere(uid: &str) -> Outcome<Option<Node>> {
    let known: Option<(String,)> = db::statement(PRIVATE_BEFORE)
        .bind(me()?.id)
        .bind(uid.to_owned())
        .one()?;
    Ok(known.and_then(|(text,)| vcard::parse(&text).ok()))
}

fn last_known(shelf: &Shelf, sent: &Incoming, old: Option<&Head>) -> Outcome<Option<Node>> {
    if let Some(old) = old.filter(|old| old.uid == sent.uid) {
        let held = super::held(&[old.card])?;
        return Ok(held.first().and_then(|held| held.node().ok()));
    }
    let found = private_elsewhere(&sent.uid)?;
    let is_public = vcard::first_text(&sent.node, "CLASS").eq_ignore_ascii_case("PUBLIC");
    if found.is_some() && !is_public && shelf.right != Right::Owner {
        return Err(Fault::Denied(
            "A private contact stays in your own address books",
        ));
    }
    Ok(found)
}

fn carried(shelf: &Shelf, mut sent: Incoming, old: Option<&Head>) -> Outcome<Incoming> {
    let before = last_known(shelf, &sent, old)?;
    if before.is_some_and(|before| vcard::carry(&mut sent.node, &before)) {
        sent.data = sent.node.render();
        sent.is_as_sent = false;
    }
    Ok(sent)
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
    if condition.holds(old.map(|old| old.etag.as_str())) {
        Ok(())
    } else {
        Err(Fault::Changed)
    }
}

fn store(
    work: &mut Work,
    shelf: &Shelf,
    uri: &str,
    old: Option<&Head>,
    sent: Incoming,
) -> Outcome<Kept> {
    let card = old.map(|old| old.card);
    let key = (shelf.key, sent.uid);
    let held = rows::kept(std::slice::from_ref(&key))?;
    let is_taken = |other: &rows::Kept| other.card != card && !work.takes_out(other.card);
    if held.values().any(is_taken) {
        return Err(Fault::UidTaken(key.1));
    }
    if let Some(old) = old.filter(|old| old.uid != key.1) {
        let turn = work.next(shelf.key, 0)?;
        work.renamed.push(Spot::gone(old.card, shelf.key, turn));
    }
    let turn = work.next(shelf.key, i64::from(old.is_none()))?;
    let place = Place {
        book: shelf.key,
        etag: rows::etag(shelf.key, turn, &key.1, work.now),
        uid: key.1,
        turn,
        now: work.now,
    };
    let new = record::read(place, sent.node, sent.data)?;
    if new.private && !shelf.takes_private() {
        return Err(Fault::Denied(
            "This address book belongs to nobody, so it takes no private contacts",
        ));
    }
    let kept = Kept {
        etag: new.etag.clone(),
        is_new: old.is_none(),
        is_as_sent: sent.is_as_sent,
    };
    work.put.push(Wanted {
        card,
        uri: Some(uri.to_owned()),
        new,
    });
    Ok(kept)
}

fn at(shelf: &Shelf, uri: &str) -> Outcome<Option<Head>> {
    Ok(by_uri(shelf, &[uri.to_owned()])?.pop())
}

pub fn put(shelf: &Shelf, uri: &str, data: String, condition: &Condition) -> Outcome<Kept> {
    writable(shelf)?;
    let card = Incoming::read(data)?;
    whole(|| {
        let mut work = Work::open(vec![shelf.key])?;
        let old = at(shelf, uri)?;
        guard(shelf, old.as_ref(), condition)?;
        let card = carried(shelf, card, old.as_ref())?;
        let kept = store(&mut work, shelf, uri, old.as_ref(), card)?;
        work.settle(&Step::elsewhere()?)?;
        Ok(kept)
    })
}

pub fn remove(shelf: &Shelf, uri: &str, condition: &Condition) -> Outcome<()> {
    writable(shelf)?;
    whole(|| {
        let mut work = Work::open(vec![shelf.key])?;
        let old = at(shelf, uri)?;
        guard(shelf, old.as_ref(), condition)?;
        let old = old.ok_or(Fault::Missing)?;
        work.leave(shelf.key, old.card)?;
        Ok(work.settle(&Step::elsewhere()?)?)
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
        let mut work = Work::open(vec![from.key, to.key])?;
        let source = at(from, wanted.uri)?.ok_or(Fault::Missing)?;
        guard(from, Some(&source), &Condition::Always)?;
        let old = at(to, wanted.new_uri)?;
        if old.is_some() && !wanted.may_replace {
            return Err(Fault::Changed);
        }
        guard(to, old.as_ref(), &Condition::Always)?;
        let mut held = read(vec![source])?;
        let (source, data) = held.pop().ok_or(Fault::Missing)?;
        if wanted.is_move {
            work.leave(from.key, source.card)?;
        }
        let card = Incoming::read(data)?;
        let kept = store(&mut work, to, wanted.new_uri, old.as_ref(), card)?;
        work.settle(&Step::elsewhere()?)?;
        Ok(kept)
    })
}
