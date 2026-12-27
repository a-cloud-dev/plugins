use std::collections::BTreeMap;

use acloud::prelude::*;

use crate::books::Books;
use crate::change;
use crate::list::{self, ListQuery};
use crate::prefs::Prefs;
use crate::vcard::{self, Fields};

const NOTES_ON_PAPER: usize = 1000;
const MOST_CHOSEN: usize = 100;

#[acloud::data]
pub struct Portion {
    pub people: Vec<Fields>,
    pub pages: i64,
    pub total: i64,
}

fn shortened(notes: &str) -> String {
    let mut short: String = notes.chars().take(NOTES_ON_PAPER).collect();
    if short.len() < notes.len() {
        short.push('…');
    }
    short
}

fn cards(books: &Books, ids: &[Id]) -> Result<Vec<Fields>> {
    let mut found = BTreeMap::new();
    for held in change::held(books, ids)? {
        if let Ok(node) = held.node() {
            let mut fields = vcard::fields(&node);
            fields.notes = shortened(&fields.notes);
            found.insert(held.id, fields);
        }
    }
    Ok(ids.iter().filter_map(|id| found.remove(id)).collect())
}

pub fn portion(books: &Books, prefs: &Prefs, query: &ListQuery) -> Result<Portion> {
    let found = list::find(books, prefs, query)?;
    let ids: Vec<Id> = found.rows.iter().map(|row| row.id).collect();
    Ok(Portion {
        people: cards(books, &ids)?,
        pages: found.pages,
        total: found.total,
    })
}

pub fn chosen(books: &Books, ids: &[Id]) -> Result<Portion> {
    let people = cards(books, &ids[..ids.len().min(MOST_CHOSEN)])?;
    Ok(Portion {
        total: i64::try_from(people.len())?,
        pages: 1,
        people,
    })
}

#[cfg(test)]
mod tests {
    use super::shortened;

    #[test]
    fn a_long_note_is_cut_on_paper_and_a_short_one_stays() {
        assert_eq!(shortened("Rings twice"), "Rings twice");
        let long = shortened(&"ü".repeat(2_000));
        assert_eq!(long.chars().count(), 1_001);
        assert!(long.ends_with('…'));
    }
}
