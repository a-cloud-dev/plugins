use std::collections::BTreeMap;
use std::time::Duration;

use acloud::ErrorKind;
use acloud::prelude::*;

use crate::books::{Book, Books};
use crate::budget::Budget;
use crate::journal::Step;
use crate::shelf::{self, Changes, Held, Version};
use crate::tables::Card;
use crate::vcard::{self, Node};
use crate::{photos, text};

const AT_ONCE: usize = 100;
const MOST_OPERATIONS: usize = 200;
const WORK_FOR: Duration = Duration::from_secs(8);
const CARDS_A_CALL: usize = 700;
const MOST_TRIES: usize = 6;
const HEAVY: usize = 600 * 1024;
pub const MOST_SELECTED: usize = 25_000;
const CHECKED_AT_ONCE: usize = 5_000;

pub struct Plan {
    changes: Changes,
    weight: usize,
}

fn version(book: &Book, held: &Held) -> Version {
    Version {
        shelf: book.held.id.clone(),
        uid: held.uid.clone(),
        etag: held.etag.clone(),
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
        Ok(())
    }

    pub fn add(&mut self, book: &Book, uid: &str, data: String) -> Result<()> {
        self.weigh(data.len());
        self.with(book, |changes| changes.add(&book.held.id, uid, data))
    }

    pub fn replace(&mut self, book: &Book, held: &Held, data: String) -> Result<()> {
        self.weigh(data.len());
        self.with(book, |changes| changes.replace(version(book, held), data))
    }

    pub fn save(&mut self, book: &Book, held: &Held, node: &Node) -> Result<()> {
        self.replace(book, held, whole(node, held.photo)?)
    }

    pub fn remove(&mut self, book: &Book, held: &Held) -> Result<()> {
        self.with(book, |changes| changes.remove(version(book, held)))
    }

    pub fn relocate(&mut self, from: &Book, held: &Held, to: &Book) -> Result<()> {
        to.require_write()?;
        if let Some(photo) = held.photo {
            self.weigh(photos::size(photo)?);
        }
        self.with(from, |changes| {
            changes.relocate(version(from, held), &to.held.id);
        })
    }

    pub fn apply(self, step: &Step) -> Result<()> {
        self.changes.apply(step)
    }
}

pub fn held(books: &Books, ids: &[Id]) -> Result<Vec<Held>> {
    let scopes = books.scopes();
    let mut found = shelf::held(ids)?;
    found.retain(|held| scopes.contains(&held.scope));
    Ok(found)
}

pub fn one(books: &Books, id: Id) -> Result<Held> {
    held(books, &[id])?.pop().ok_or_else(Error::not_found)
}

pub fn card(books: &Books, id: Id) -> Result<Brief> {
    let found = Card::query().filter(Card::ID.eq(id)).only::<Brief>();
    let card = found.first()?.ok_or_else(Error::not_found)?;
    books.by_scope(card.scope)?;
    Ok(card)
}

#[derive(Fields)]
#[fields(Card)]
pub struct Brief {
    pub scope: i64,
    pub uid: String,
    pub etag: String,
    pub name: String,
    pub photo: Option<Id>,
    pub changed_at: Timestamp,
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
        .map(|held| (held.id, held))
        .collect();
    let mut taken = 0;
    for id in ids {
        if plan.is_heavy() {
            break;
        }
        taken += 1;
        if let Some(held) = found.remove(id) {
            work(&mut plan, books.by_scope(held.scope)?, &held)?;
        }
    }
    let done = Taken {
        changed: plan.changes.len(),
        ids: taken,
        weight: plan.weight,
    };
    plan.apply(step)?;
    Ok(done)
}

pub fn until_free<T>(mut work: impl FnMut() -> Result<T>) -> Result<T> {
    let mut tries = 1;
    loop {
        match work() {
            Err(error) if error.kind() == ErrorKind::Conflict && tries < MOST_TRIES => {
                tries += 1;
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
        return Err(Error::invalid("choose at most 25,000 contacts at once"));
    }
    require_write(books, ids)?;
    let (mut count, mut left, mut budget) = (0, ids, call_budget());
    while !left.is_empty() && !budget.is_spent() {
        let some = &left[..left.len().min(AT_ONCE)];
        let taken = until_free(|| try_some(books, step, some, &mut work))?;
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

fn require_write(books: &Books, ids: &[Id]) -> Result<()> {
    let mut is_any_seen = ids.is_empty();
    for some in ids.chunks(CHECKED_AT_ONCE) {
        let rows: Vec<(i64,)> = acloud::db::statement(
            "SELECT DISTINCT scope FROM card
             WHERE id = ANY(cast(cast($1 AS text) AS bigint[]))",
        )
        .bind(text::id_list(some))
        .rows()?;
        for (scope,) in rows {
            if let Ok(book) = books.by_scope(scope) {
                book.require_write()?;
                is_any_seen = true;
            }
        }
    }
    if is_any_seen {
        Ok(())
    } else {
        Err(Error::denied())
    }
}

pub fn new_uid() -> String {
    Uuid::random().to_string()
}

pub fn by_uid(books: &Books, collection: &str, uid: &str) -> Result<Id> {
    let near = books
        .by_id(collection)
        .ok()
        .map(|book| book.held.id.clone());
    let row: Option<(Id,)> = acloud::db::statement(
        "SELECT id FROM card WHERE uid = $1
           AND scope = ANY(cast(cast($2 AS text) AS bigint[]))
         ORDER BY book::text = $3 DESC, id LIMIT 1",
    )
    .bind(text::cut(uid, 1000).to_owned())
    .bind(text::id_list(&books.scopes()))
    .bind(near.unwrap_or_default())
    .one()?;
    row.map(|(id,)| id).ok_or_else(Error::not_found)
}
