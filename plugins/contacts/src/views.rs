use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::books::Books;
use crate::colleagues::{Card, Colleague};
use crate::contacted::Circle;
use crate::deeds::Deeds;
use crate::events::Events;
use crate::exchange::export::State;
use crate::exchange::import::Report;
use crate::history;
use crate::history::Undo;
use crate::labels::{self, LabelRow};
use crate::list::{Found, ListQuery};
use crate::merge::{Group, Groups};
use crate::person::Shown;
use crate::prefs::{self, Prefs};
use crate::reached;
use crate::sharing::{self, BookRow};

#[data]
pub struct Frame {
    pub books: Vec<BookRow>,
    pub labels: Vec<LabelRow>,
    pub prefs: Prefs,
    pub total: i64,
    pub undo: Option<Undo>,
    pub has_written: bool,
}

impl Frame {
    pub fn load(books: &Books, person: &str) -> Result<Self> {
        Self::of(books, person, false)
    }

    pub fn of(books: &Books, person: &str, with_shares: bool) -> Result<Self> {
        let rows = sharing::rows(books, with_shares)?;
        Ok(Self {
            total: rows.iter().map(|row| row.count).sum(),
            books: rows,
            labels: labels::all(books, person)?,
            prefs: prefs::load(person)?,
            undo: history::latest(books, person)?,
            has_written: reached::has_any(person)?,
        })
    }
}

#[acloud::view]
pub struct People {
    pub frame: Frame,
    pub query: ListQuery,
    pub found: Found,
    pub colleagues: Vec<Colleague>,
}

#[acloud::view]
pub struct Person {
    pub frame: Frame,
    pub person: Option<Shown>,
    pub colleague: Option<Colleague>,
}

#[acloud::view]
pub struct Directory {
    pub frame: Frame,
    pub q: String,
    pub people: Vec<Colleague>,
}

#[acloud::view]
pub struct DirectoryCard {
    pub frame: Frame,
    pub card: Option<Card>,
}

#[acloud::view]
pub struct EditPerson {
    pub frame: Frame,
    pub person: Option<Shown>,
    pub label: String,
    pub book: String,
    pub name: String,
    pub picture: String,
}

#[acloud::view]
pub struct Merge {
    pub frame: Frame,
    pub of: String,
    pub suggestions: Groups,
}

#[acloud::view]
pub struct MergeChosen {
    pub frame: Frame,
    pub group: Group,
}

#[acloud::view]
pub struct Exchange {
    pub frame: Frame,
    pub problem: String,
    pub label: String,
    pub book: String,
}

#[acloud::view]
pub struct Importing {
    pub frame: Frame,
    pub report: Report,
}

#[acloud::view]
pub struct Exported {
    pub frame: Frame,
    pub state: State,
}

#[acloud::view]
pub struct History {
    pub frame: Frame,
    pub deeds: Deeds,
}

#[acloud::view]
pub struct Bin {
    pub frame: Frame,
    pub events: Events,
}

#[acloud::view]
pub struct Often {
    pub frame: Frame,
    pub circle: Circle,
}

#[acloud::view]
pub struct Others {
    pub frame: Frame,
    pub circle: Circle,
}

#[acloud::view]
pub struct AddressBooks {
    pub frame: Frame,
}

#[data]
pub struct Before {
    pub fields: Value,
}

#[acloud::view]
pub struct Print {
    pub frame: Frame,
    pub query: ListQuery,
    pub ids: Vec<Id>,
}
