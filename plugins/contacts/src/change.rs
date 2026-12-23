use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use acloud::ErrorKind;
use acloud::collections::{Batch, Key, Object};
use acloud::prelude::*;

use crate::books::{Book, Books};
use crate::mirror::{self, Cause};
use crate::store::{self, Old};
use crate::tables::Card;
use crate::vcard::{self, Node};
use crate::{photos, text};

const AT_ONCE: usize = 100;
const MOST_OPERATIONS: usize = 200;
const PULL_FOR: Duration = Duration::from_secs(10);
pub const MOST_SELECTED: usize = 1000;

pub struct Step {
    pub id: String,
    pub action: String,
    pub person: String,
}

pub struct Held {
    pub mirror: Id,
    pub old: Old,
}

pub struct Plan {
    batch: Batch,
    count: usize,
    touched: BTreeSet<Id>,
    left: Vec<(String, String)>,
}

impl Step {
    pub fn new(action: &str) -> Result<Self> {
        Ok(Self {
            id: Uuid::random().to_string(),
            action: action.to_owned(),
            person: me()?.id,
        })
    }
}

impl Held {
    pub fn node(&self) -> Result<Node> {
        vcard::parse(&self.old.data)
            .map_err(|_| Error::invalid("this contact is too large or damaged to change"))
    }

    fn object(&self, book: &Book) -> Object {
        Object {
            key: Key::new(&book.held.id, &self.old.uid),
            etag: self.old.etag.clone(),
            component: "VCARD".to_owned(),
            data: String::new(),
            masked: false,
        }
    }
}

pub fn whole(node: &Node, photo: Option<Id>) -> Result<String> {
    let Some(photo) = photo else {
        return Ok(node.render());
    };
    let picture = photos::read(photo)?;
    let mut node = node.clone();
    vcard::set_picture(&mut node, picture.as_ref());
    Ok(node.render())
}

impl Plan {
    pub fn new() -> Self {
        Self {
            batch: Batch::new(),
            count: 0,
            touched: BTreeSet::new(),
            left: Vec::new(),
        }
    }

    pub fn has_room(&self, more: usize) -> bool {
        self.count + more <= MOST_OPERATIONS
    }

    fn with(&mut self, book: &Book, add: impl FnOnce(Batch) -> Batch) -> Result<()> {
        book.require_write()?;
        self.batch = add(std::mem::take(&mut self.batch));
        self.count += 1;
        self.touched.insert(book.mirror);
        Ok(())
    }

    pub fn add(&mut self, book: &Book, uid: &str, data: String) -> Result<()> {
        self.with(book, |batch| batch.add(&book.held.id, uid, data))
    }

    pub fn replace(&mut self, book: &Book, held: &Held, data: String) -> Result<()> {
        self.with(book, |batch| batch.replace(&held.object(book), data))
    }

    pub fn save(&mut self, book: &Book, held: &Held, node: &Node) -> Result<()> {
        self.replace(book, held, whole(node, held.old.photo)?)
    }

    pub fn remove(&mut self, book: &Book, held: &Held) -> Result<()> {
        self.with(book, |batch| batch.remove(&held.object(book)))
    }

    pub fn relocate(&mut self, from: &Book, held: &Held, to: &Book) -> Result<()> {
        to.require_write()?;
        self.touched.insert(to.mirror);
        self.left.push((from.held.id.clone(), held.old.uid.clone()));
        self.with(from, |batch| batch.move_to(&held.object(from), &to.held.id))
    }

    pub fn apply(self, books: &Books, step: &Step) -> Result<()> {
        if self.count == 0 {
            return Ok(());
        }
        let applied = self.batch.apply()?;
        let mut written = BTreeMap::new();
        for one in applied.items {
            written.insert((one.key.collection, one.key.uid), one.etag);
        }
        written.extend(self.left.into_iter().map(|key| (key, None)));
        let cause = Cause {
            step: step.id.clone(),
            action: step.action.clone(),
            person: step.person.clone(),
            written,
        };
        pull(books, &self.touched, Some(&cause))
    }
}

fn pull(books: &Books, touched: &BTreeSet<Id>, cause: Option<&Cause>) -> Result<()> {
    let until = Timestamp::now().plus(PULL_FOR);
    for mirror in touched {
        mirror::pull(books.by_mirror(*mirror)?, cause, until)?;
    }
    Ok(())
}

pub fn held(books: &Books, ids: &[Id]) -> Result<Vec<Held>> {
    let rows: Vec<(Id, Id)> = acloud::db::statement(
        "SELECT id, mirror FROM card
         WHERE id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
           AND mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($2)))",
    )
    .bind(mirror::ids_json(ids))
    .bind(mirror::ids_json(&books.mirrors()))
    .rows()?;
    let places: BTreeMap<Id, Id> = rows.into_iter().collect();
    let seen: Vec<Id> = places.keys().copied().collect();
    let found = store::read(&seen)?.into_iter().filter_map(|old| {
        Some(Held {
            mirror: *places.get(&old.id)?,
            old,
        })
    });
    Ok(found.collect())
}

pub fn one(books: &Books, id: Id) -> Result<Held> {
    held(books, &[id])?.pop().ok_or_else(Error::not_found)
}

pub fn card(books: &Books, id: Id) -> Result<Card> {
    let card = Card::get(id)?;
    books.by_mirror(card.mirror)?;
    Ok(card)
}

fn try_some(
    books: &Books,
    step: &Step,
    ids: &[Id],
    work: &mut impl FnMut(&mut Plan, &Book, &Held) -> Result<()>,
) -> Result<usize> {
    let mut plan = Plan::new();
    for held in held(books, ids)? {
        work(&mut plan, books.by_mirror(held.mirror)?, &held)?;
    }
    let count = plan.count;
    plan.apply(books, step)?;
    Ok(count)
}

pub fn each(
    books: &Books,
    step: &Step,
    ids: &[Id],
    mut work: impl FnMut(&mut Plan, &Book, &Held) -> Result<()>,
) -> Result<usize> {
    if ids.len() > MOST_SELECTED {
        return Err(Error::invalid("choose at most 1000 contacts at once"));
    }
    for held in ids.chunks(AT_ONCE) {
        let writable = writable_only(books, held)?;
        if !writable {
            return Err(Error::denied());
        }
    }
    let mut count = 0;
    for some in ids.chunks(AT_ONCE) {
        count += match try_some(books, step, some, &mut work) {
            Err(error) if error.kind() == ErrorKind::Conflict => {
                pull(books, &books.mirrors().into_iter().collect(), None)?;
                try_some(books, step, some, &mut work)?
            }
            other => other?,
        };
    }
    Ok(count)
}

fn writable_only(books: &Books, ids: &[Id]) -> Result<bool> {
    let rows: Vec<(Id,)> = acloud::db::statement(
        "SELECT DISTINCT mirror FROM card
         WHERE id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))",
    )
    .bind(mirror::ids_json(ids))
    .rows()?;
    let allowed = rows
        .iter()
        .all(|(mirror,)| books.by_mirror(*mirror).is_ok_and(|book| book.can_write()));
    Ok(allowed)
}

pub fn new_uid() -> String {
    Uuid::random().to_string()
}

pub fn by_uid(books: &Books, collection: &str, uid: &str) -> Result<Id> {
    let book = books.by_id(collection)?;
    let row: Option<(Id,)> =
        acloud::db::statement("SELECT id FROM card WHERE mirror = $1 AND uid = $2")
            .bind(book.mirror)
            .bind(text::cut(uid, 1000).to_owned())
            .one()?;
    row.map(|(id,)| id).ok_or_else(Error::not_found)
}
