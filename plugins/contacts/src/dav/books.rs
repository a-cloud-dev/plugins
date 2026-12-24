use std::collections::BTreeMap;

use super::Who;
use super::refusal::{Answer, Refusal};
use crate::shelf::{self, Right, Shelf};

const SHARED: &str = "_shared_by_";

pub struct Book {
    pub shelf: Shelf,
    pub segment: String,
    pub owner: Option<String>,
}

pub struct Library(pub Vec<Book>);

pub fn is_shared_name(segment: &str) -> bool {
    segment.contains(SHARED)
}

impl Library {
    pub fn open(who: &Who<'_>) -> Answer<Self> {
        let shelves = shelf::readable()?;
        let lent = shelves.iter().filter(|one| one.right != Right::Owner);
        let owners: Vec<&str> = lent.map(|one| one.owner.as_str()).collect();
        let accounts = if owners.is_empty() {
            Vec::new()
        } else {
            (who.accounts)(&owners)?
        };
        let known: BTreeMap<String, String> = owners
            .iter()
            .zip(accounts)
            .filter_map(|(id, account)| Some(((*id).to_owned(), account?)))
            .collect();
        let books = shelves.into_iter().filter_map(|shelf| {
            if shelf.right == Right::Owner {
                let segment = shelf.uri.clone();
                return Some(Book {
                    shelf,
                    segment,
                    owner: None,
                });
            }
            let owner = known.get(&shelf.owner)?.clone();
            Some(Book {
                segment: format!("{}{SHARED}{owner}", shelf.uri),
                shelf,
                owner: Some(owner),
            })
        });
        Ok(Self(books.collect()))
    }

    pub fn take(self, segment: &str) -> Answer<Book> {
        let mut all = self.0.into_iter();
        all.find(|book| book.segment == segment)
            .ok_or_else(Refusal::not_found)
    }

    pub fn find(&self, segment: &str) -> Answer<&Book> {
        let mut all = self.0.iter();
        all.find(|book| book.segment == segment)
            .ok_or_else(Refusal::not_found)
    }
}
