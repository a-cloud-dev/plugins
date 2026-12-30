use std::time::Duration;

use acloud::blobs;
use acloud::prelude::*;

use super::known::{Alike, alike_before};
use super::source::{self, AT_ONCE, Piece};
use crate::books::{Book, Books};
use crate::budget::Budget;
use crate::shelf;
use crate::tables::Import;
use crate::text::{cut, fold};
use crate::vcard::{self, Fields};

const PER_PAGE: usize = 25;
const MOST_SHOWN: usize = 200;
const COUNT_FOR: Duration = Duration::from_secs(2);
const MOST_COUNTED: usize = 2_000;

#[acloud::data]
pub struct Seen {
    pub place: usize,
    pub name: String,
    pub company: String,
    pub email: String,
    pub phone: String,
    pub state: String,
    pub like: Option<Id>,
    pub like_name: String,
}

#[acloud::data]
pub struct Sight {
    pub rows: Vec<Seen>,
    pub page: usize,
    pub pages: usize,
}

type Read = std::result::Result<(String, Fields), &'static str>;

fn read(state: &Import, from: usize, until: usize) -> Result<Vec<Read>> {
    let blob = blobs::get(&state.blob)?;
    let total = usize::try_from(state.total)?;
    let mut found = Vec::new();
    while from + found.len() < until {
        let at = from + found.len();
        let piece: Piece = source::piece(&blob, &state.cuts.0, total, at)?;
        let end = piece.end().min(until);
        if end <= at {
            break;
        }
        found.extend((at..end).map(|at| {
            let (uid, node) = piece.source.node(at - piece.first)?;
            Ok((uid, vcard::fields(&node)))
        }));
    }
    Ok(found)
}

fn shown(text: &str) -> String {
    cut(text, MOST_SHOWN).to_owned()
}

fn first(list: &[vcard::Labeled]) -> String {
    list.first()
        .map(|one| shown(&one.value))
        .unwrap_or_default()
}

enum Judged {
    Broken(&'static str),
    Known(Fields),
    Near(Fields, Alike),
    New(Fields),
}

impl Judged {
    fn state(&self) -> &str {
        match self {
            Self::Broken(reason) => reason,
            Self::Known(_) => "known",
            Self::Near(_, like) if like.is_same => "same",
            Self::Near(person, like) if fold(&person.name) == fold(&like.name) => "same_name",
            Self::Near(..) => "other_name",
            Self::New(_) => "new",
        }
    }

    fn seen(self, place: usize) -> Seen {
        let state = self.state().to_owned();
        let (person, like) = match self {
            Self::Broken(_) => (Fields::default(), None),
            Self::Known(person) | Self::New(person) => (person, None),
            Self::Near(person, like) => (person, Some(like)),
        };
        Seen {
            place,
            name: shown(&person.name),
            company: shown(&person.company),
            email: first(&person.emails),
            phone: first(&person.phones),
            state,
            like: like.as_ref().map(|one| one.id),
            like_name: like.map(|one| one.name).unwrap_or_default(),
        }
    }
}

fn judge(books: &Books, book: &Book, step: &str, read: Vec<Read>) -> Result<Vec<Judged>> {
    let people: Vec<&(String, Fields)> = read.iter().filter_map(|one| one.as_ref().ok()).collect();
    let uids: Vec<&str> = people.iter().map(|(uid, _)| uid.as_str()).collect();
    let held = shelf::ids(&book.held, &uids)?;
    let fields: Vec<&Fields> = people.iter().map(|(_, fields)| fields).collect();
    let mut near = alike_before(books, step, &fields)?.into_iter();
    let judged = read.into_iter().map(|one| match one {
        Err(reason) => Judged::Broken(reason),
        Ok((uid, person)) => match near.next().flatten() {
            _ if held.contains_key(&uid) => Judged::Known(person),
            Some(like) => Judged::Near(person, like),
            None => Judged::New(person),
        },
    });
    Ok(judged.collect())
}

pub fn sight(books: &Books, book: &Book, state: &Import, page: usize) -> Result<Sight> {
    let total = usize::try_from(state.total)?;
    let pages = total.div_ceil(PER_PAGE);
    let page = page.min(pages.saturating_sub(1));
    let from = page * PER_PAGE;
    let read = read(state, from, total.min(from + PER_PAGE))?;
    let judged = judge(books, book, &state.step, read)?
        .into_iter()
        .enumerate();
    Ok(Sight {
        rows: judged.map(|(at, one)| one.seen(from + at + 1)).collect(),
        page,
        pages,
    })
}

pub fn count(books: &Books, book: &Book, state: &mut Import) -> Result<()> {
    let mut budget = Budget::new(COUNT_FOR, MOST_COUNTED);
    while state.looked < state.total && !budget.is_spent() {
        let from = usize::try_from(state.looked)?;
        let until = usize::try_from(state.total)?.min(from + AT_ONCE);
        let judged = judge(books, book, &state.step, read(state, from, until)?)?;
        if judged.is_empty() {
            return Err(Error::invalid("the file ends too early"));
        }
        budget.spend(judged.len(), 0);
        state.looked += i64::try_from(judged.len())?;
        for one in &judged {
            match one.state() {
                "same" => state.same += 1,
                "new" | "same_name" | "other_name" => state.fresh += 1,
                _ => {}
            }
        }
    }
    Ok(())
}
