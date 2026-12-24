use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use acloud::ErrorKind;
use acloud::prelude::*;

use crate::books::{Book, Books};
use crate::budget::Budget;
use crate::mirror::{self, Cause};
use crate::shelf::{Changes, Version};
use crate::store::{self, Old};
use crate::tables::Card;
use crate::vcard::{self, Node};
use crate::{photos, text};

const AT_ONCE: usize = 100;
const MOST_OPERATIONS: usize = 200;
const PULL_FOR: Duration = Duration::from_secs(10);
const CARDS_A_CHANGE: usize = 1_000;
const WORK_FOR: Duration = Duration::from_secs(8);
const CARDS_A_CALL: usize = 700;
const MOST_TRIES: usize = 6;
const HEAVY: usize = 600 * 1024;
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
    changes: Changes,
    weight: usize,
    touched: BTreeSet<Id>,
}

impl Step {
    pub fn new(action: &str) -> Result<Self> {
        Ok(Self {
            id: Uuid::random().to_string(),
            action: action.to_owned(),
            person: me()?.id,
        })
    }

    pub fn again(action: &str, given: &str) -> Result<Self> {
        let mut step = Self::new(action)?;
        let known: Option<(String,)> = acloud::db::statement(
            "SELECT step FROM change WHERE step = $1 AND person = $2 AND action = $3
               AND at > now() - interval '1 hour' LIMIT 1",
        )
        .bind(text::cut(given, 100).to_owned())
        .bind(step.person.clone())
        .bind(action.to_owned())
        .one()?;
        if let Some((id,)) = known.filter(|_| !given.is_empty()) {
            step.id = id;
        }
        Ok(step)
    }
}

impl Held {
    pub fn node(&self) -> Result<Node> {
        vcard::parse(&self.old.data)
            .map_err(|_| Error::invalid("this contact is too large or damaged to change"))
    }

    fn version(&self, book: &Book) -> Version {
        Version {
            shelf: book.held.id.clone(),
            uid: self.old.uid.clone(),
            etag: self.old.etag.clone(),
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
            changes: Changes::default(),
            weight: 0,
            touched: BTreeSet::new(),
        }
    }

    pub fn weigh(&mut self, bytes: usize) {
        self.weight += bytes;
    }

    pub fn is_heavy(&self) -> bool {
        self.weight > HEAVY
    }

    pub fn weight(&self) -> usize {
        self.weight
    }

    pub fn has_room(&self, more: usize) -> bool {
        self.changes.len() + more <= MOST_OPERATIONS
    }

    fn with(&mut self, book: &Book, add: impl FnOnce(&mut Changes)) -> Result<()> {
        book.require_write()?;
        add(&mut self.changes);
        self.touched.insert(book.mirror);
        Ok(())
    }

    pub fn add(&mut self, book: &Book, uid: &str, data: String) -> Result<()> {
        self.weigh(data.len());
        self.with(book, |changes| changes.add(&book.held.id, uid, data))
    }

    pub fn replace(&mut self, book: &Book, held: &Held, data: String) -> Result<()> {
        self.weigh(data.len());
        self.with(book, |changes| changes.replace(held.version(book), data))
    }

    pub fn save(&mut self, book: &Book, held: &Held, node: &Node) -> Result<()> {
        self.replace(book, held, whole(node, held.old.photo)?)
    }

    pub fn remove(&mut self, book: &Book, held: &Held) -> Result<()> {
        self.with(book, |changes| changes.remove(held.version(book)))
    }

    pub fn relocate(&mut self, from: &Book, held: &Held, to: &Book) -> Result<()> {
        to.require_write()?;
        if let Some(photo) = held.old.photo {
            self.weigh(photos::size(photo)?);
        }
        self.touched.insert(to.mirror);
        self.with(from, |changes| {
            changes.relocate(held.version(from), &to.held.id);
        })
    }

    pub fn apply(self, books: &Books, step: &Step) -> Result<()> {
        if self.changes.len() == 0 {
            return Ok(());
        }
        let written = self.changes.apply()?;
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
    let mut budget = Budget::new(PULL_FOR, CARDS_A_CHANGE);
    for mirror in touched {
        mirror::pull(books.by_mirror(*mirror)?, cause, &mut budget)?;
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

pub struct Reached {
    pub count: usize,
    pub left: Vec<Id>,
}

struct Taken {
    changed: usize,
    ids: usize,
    weight: usize,
}

pub fn call_budget() -> Budget {
    Budget::new(WORK_FOR, CARDS_A_CALL)
}

fn try_some(
    books: &Books,
    step: &Step,
    ids: &[Id],
    work: &mut impl FnMut(&mut Plan, &Book, &Held) -> Result<()>,
) -> Result<Taken> {
    let mut plan = Plan::new();
    let mut found: BTreeMap<Id, Held> = held(books, ids)?
        .into_iter()
        .map(|held| (held.old.id, held))
        .collect();
    let mut taken = 0;
    for id in ids {
        if plan.is_heavy() {
            break;
        }
        taken += 1;
        if let Some(held) = found.remove(id) {
            work(&mut plan, books.by_mirror(held.mirror)?, &held)?;
        }
    }
    let done = Taken {
        changed: plan.changes.len(),
        ids: taken,
        weight: plan.weight,
    };
    plan.apply(books, step)?;
    Ok(done)
}

fn try_until_free(
    books: &Books,
    step: &Step,
    ids: &[Id],
    work: &mut impl FnMut(&mut Plan, &Book, &Held) -> Result<()>,
) -> Result<Taken> {
    let mut tries = 1;
    loop {
        match try_some(books, step, ids, work) {
            Err(error) if error.kind() == ErrorKind::Conflict && tries < MOST_TRIES => {
                tries += 1;
                pull(books, &books.mirrors().into_iter().collect(), None)?;
            }
            other => return other,
        }
    }
}

pub fn each(
    books: &Books,
    step: &Step,
    ids: &[Id],
    mut work: impl FnMut(&mut Plan, &Book, &Held) -> Result<()>,
) -> Result<Reached> {
    if ids.len() > MOST_SELECTED {
        return Err(Error::invalid("choose at most 1000 contacts at once"));
    }
    for held in ids.chunks(AT_ONCE) {
        let writable = writable_only(books, held)?;
        if !writable {
            return Err(Error::denied());
        }
    }
    let (mut count, mut left, mut budget) = (0, ids, call_budget());
    while !left.is_empty() && !budget.is_spent() {
        let some = &left[..left.len().min(AT_ONCE)];
        let taken = try_until_free(books, step, some, &mut work)?;
        acloud::db::save()?;
        count += taken.changed;
        left = &left[taken.ids..];
        budget.spend(taken.ids, taken.weight);
    }
    Ok(Reached {
        count,
        left: left.to_vec(),
    })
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
    let near = books.by_id(collection).ok().map(|book| book.mirror);
    let row: Option<(Id,)> = acloud::db::statement(
        "SELECT id FROM card WHERE uid = $1
           AND mirror = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($2)))
         ORDER BY mirror IS NOT DISTINCT FROM $3 DESC, id LIMIT 1",
    )
    .bind(text::cut(uid, 1000).to_owned())
    .bind(mirror::ids_json(&books.mirrors()))
    .bind(near)
    .one()?;
    row.map(|(id,)| id).ok_or_else(Error::not_found)
}
