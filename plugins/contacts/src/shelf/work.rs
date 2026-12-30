use std::collections::BTreeMap;

use acloud::prelude::*;

use super::put::{self, Wanted};
use super::rows::{self, Spot};
use super::sheets::{Fault, Outcome};
use super::texts::{self, Held};
use crate::finding;
use crate::journal::{self, Event, Now, Step};
use crate::tables::NewCard;
use crate::tally;

const MOST_CARDS: i64 = 50_000;

pub(super) struct Work {
    turns: BTreeMap<Id, (i64, i64)>,
    pub gone: Vec<Spot>,
    pub renamed: Vec<Spot>,
    pub moved: Vec<Spot>,
    pub put: Vec<Wanted>,
    pub now: Timestamp,
}

fn scope_of(old: &Held, book: Id) -> i64 {
    old.scope.signum() * book.get()
}

fn told(card: &NewCard, text: String) -> Now {
    Now {
        scope: card.scope,
        uid: card.uid.clone(),
        name: card.name.clone(),
        etag: card.etag.clone(),
        photo: card.photo,
        text,
    }
}

impl Work {
    pub fn open(books: Vec<Id>) -> Result<Self> {
        Ok(Self {
            turns: rows::lock(books)?,
            gone: Vec::new(),
            renamed: Vec::new(),
            moved: Vec::new(),
            put: Vec::new(),
            now: Timestamp::now(),
        })
    }

    pub fn next(&mut self, book: Id, more: i64) -> Outcome<i64> {
        let (turn, cards) = self.turns.get_mut(&book).ok_or(Fault::Missing)?;
        *turn += 1;
        *cards += more;
        if more > 0 && *cards > MOST_CARDS {
            return Err(Fault::Full("an address book has at most 50,000 contacts"));
        }
        Ok(*turn)
    }

    pub fn leave(&mut self, book: Id, card: Id) -> Outcome<()> {
        let turn = self.next(book, -1)?;
        self.gone.push(Spot::gone(card, book, turn));
        Ok(())
    }

    pub fn takes_out(&self, card: Option<Id>) -> bool {
        self.gone.iter().any(|spot| Some(spot.card) == card)
    }

    fn touched(&self) -> Vec<Id> {
        let spots = self.gone.iter().chain(&self.moved).map(|spot| spot.card);
        spots
            .chain(self.put.iter().filter_map(|one| one.card))
            .collect()
    }

    fn events(&self, mut old: BTreeMap<Id, Held>) -> Vec<Event> {
        let mut events = Vec::new();
        let gone = self.gone.iter().filter_map(|spot| old.remove(&spot.card));
        events.extend(gone.map(|old| Event {
            old: Some(old),
            now: None,
        }));
        for spot in &self.moved {
            let Some(old) = old.remove(&spot.card) else {
                continue;
            };
            let now = Now {
                scope: scope_of(&old, spot.book),
                uid: old.uid.clone(),
                name: old.name.clone(),
                etag: spot.etag.clone(),
                photo: old.photo,
                text: String::new(),
            };
            events.push(Event {
                old: Some(old),
                now: None,
            });
            events.push(Event {
                old: None,
                now: Some(now),
            });
        }
        for one in &self.put {
            let old = one.card.and_then(|card| old.remove(&card));
            let is_other = old.as_ref().is_some_and(|old| old.uid != one.new.uid);
            let text = if old.is_some() {
                put::bare(&one.new)
            } else {
                String::new()
            };
            let now = Some(told(&one.new, text));
            if is_other {
                events.push(Event { old, now: None });
                events.push(Event { old: None, now });
            } else {
                events.push(Event { old, now });
            }
        }
        events
    }

    fn withdraw(&mut self) -> Result<()> {
        let put = self.put.iter().filter(|one| one.new.private);
        let put: Vec<Id> = put.filter_map(|one| one.card).collect();
        for (card, book) in rows::open(&put)? {
            let turn = self.next(book, 0)?;
            self.renamed.push(Spot::gone(card, book, turn));
        }
        Ok(())
    }

    pub fn settle(mut self, step: &Step) -> Result<()> {
        self.withdraw()?;
        let mut touched = self.touched();
        let old = texts::held(&touched)?.into_iter();
        let events = self.events(old.map(|held| (held.id, held)).collect());
        let before = tally::traits(&touched)?;
        rows::trace(&self.gone)?;
        rows::trace(&self.renamed)?;
        rows::delete(&self.gone)?;
        rows::relocate(&self.moved)?;
        touched.extend(put::put(self.put)?);
        rows::index(&touched)?;
        tally::shift(&before, &tally::traits(&touched)?)?;
        journal::note(step, events, self.now)?;
        finding::refresh(&touched)?;
        rows::advance(&self.turns)
    }
}
