use super::refusal::{Answer, Refusal};
use crate::shelf::{self, Right, Shelf};

const SHARED: &str = "_shared_by_";

pub struct Book {
    pub shelf: Shelf,
    pub segment: String,
}

impl Book {
    pub fn is_own(&self) -> bool {
        self.shelf.right == Right::Owner
    }
}

pub struct Library(pub Vec<Book>);

pub fn is_shared_name(segment: &str) -> bool {
    segment.contains(SHARED)
}

impl Library {
    pub fn open() -> Answer<Self> {
        let shelves = shelf::readable()?.into_iter();
        let books = shelves.map(|shelf| Book {
            segment: if shelf.right == Right::Owner {
                shelf.uri.clone()
            } else {
                format!("{}{SHARED}{}", shelf.uri, shelf.owner)
            },
            shelf,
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
