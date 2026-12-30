use acloud::blobs;
use acloud::prelude::*;

use super::known::{Alike, alike};
use super::source::{self, Piece};
use crate::books::{Book, Books};
use crate::shelf;
use crate::tables::Import;
use crate::text::cut;
use crate::vcard::{self, Fields};

const PER_PAGE: usize = 25;
const MOST_SHOWN: usize = 200;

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

fn seen(place: usize, person: Option<&Fields>, state: &str, like: Option<Alike>) -> Seen {
    let nobody = Fields::default();
    let person = person.unwrap_or(&nobody);
    Seen {
        place,
        name: shown(&person.name),
        company: shown(&person.company),
        email: first(&person.emails),
        phone: first(&person.phones),
        state: state.to_owned(),
        like: like.as_ref().map(|one| one.id),
        like_name: like.map(|one| one.name).unwrap_or_default(),
    }
}

pub fn sight(books: &Books, book: &Book, state: &Import, page: usize) -> Result<Sight> {
    let total = usize::try_from(state.total)?;
    let pages = total.div_ceil(PER_PAGE);
    let page = page.min(pages.saturating_sub(1));
    let from = page * PER_PAGE;
    let read = read(state, from, total.min(from + PER_PAGE))?;
    let people: Vec<&(String, Fields)> = read.iter().filter_map(|one| one.as_ref().ok()).collect();
    let uids: Vec<&str> = people.iter().map(|(uid, _)| uid.as_str()).collect();
    let held = shelf::ids(&book.held, &uids)?;
    let fields: Vec<&Fields> = people.iter().map(|(_, fields)| fields).collect();
    let mut near = alike(books, &fields)?.into_iter();
    let rows = read.iter().enumerate().map(|(at, one)| {
        let place = from + at + 1;
        match one {
            Err(reason) => seen(place, None, reason, None),
            Ok((uid, person)) => {
                let like = near.next().flatten();
                let state = match (held.contains_key(uid), &like) {
                    (true, _) => "known",
                    (false, Some(_)) => "alike",
                    (false, None) => "new",
                };
                seen(place, Some(person), state, like)
            }
        }
    });
    Ok(Sight {
        rows: rows.collect(),
        page,
        pages,
    })
}
