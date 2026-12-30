use acloud_dav::{Answer, Refusal};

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

fn segment(shelf: &Shelf) -> String {
    if !shelf.address.is_empty() {
        return shelf.address.clone();
    }
    if shelf.right == Right::Owner {
        return shelf.uri.clone();
    }
    format!("{}{SHARED}{}", shelf.uri, shelf.owner)
}

pub struct Library(pub Vec<Book>);

pub fn is_shared_name(segment: &str) -> bool {
    segment.contains(SHARED)
}

impl Library {
    pub fn open() -> Answer<Self> {
        let shelves = shelf::readable()?.into_iter();
        let books = shelves.map(|shelf| Book {
            segment: segment(&shelf),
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
