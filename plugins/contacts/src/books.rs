use acloud::prelude::*;

use acloud::pages::Answer;

use crate::shelf::{self, Right, Shelf};

const MOST_WATCHED: usize = 20;

#[derive(Clone)]
pub struct Book {
    pub held: Shelf,
}

pub struct Books {
    pub all: Vec<Book>,
}

impl Books {
    pub fn load() -> Result<Self> {
        let all = shelf::readable()?.into_iter();
        Ok(Self {
            all: all.map(|held| Book { held }).collect(),
        })
    }

    pub fn watched(&self, book: &str, answer: Answer, only: &[&str]) -> Answer {
        let held = self.all.iter().map(|book| &book.held);
        held.filter(|one| book.is_empty() || one.id == book)
            .take(MOST_WATCHED)
            .fold(answer, |page, one| page.watch(one.subject(), only))
    }

    pub fn scopes(&self) -> Vec<i64> {
        self.all.iter().flat_map(Book::scopes).collect()
    }

    pub fn within(&self, book: Option<&str>) -> Result<Vec<i64>> {
        match book.filter(|id| !id.is_empty()) {
            Some(id) => Ok(self.by_id(id)?.scopes()),
            None => Ok(self.scopes()),
        }
    }

    pub fn by_scope(&self, scope: i64) -> Result<&Book> {
        let found = self.all.iter().find(|book| book.scopes().contains(&scope));
        found.ok_or_else(Error::not_found)
    }

    pub fn by_id(&self, id: &str) -> Result<&Book> {
        let found = self.all.iter().find(|book| book.held.id == id);
        found.ok_or_else(Error::not_found)
    }

    pub fn default(&self) -> Result<&Book> {
        let mut own = self
            .all
            .iter()
            .filter(|book| book.held.right == Right::Owner);
        let first = own.clone().next();
        own.find(|book| book.held.is_default)
            .or(first)
            .or_else(|| self.all.iter().find(|book| book.can_write()))
            .ok_or_else(Error::not_found)
    }

    pub fn writable(&self, id: Option<&str>) -> Result<&Book> {
        let book = match id.filter(|id| !id.is_empty()) {
            Some(id) => self.by_id(id)?,
            None => self.default()?,
        };
        book.require_write()?;
        Ok(book)
    }
}

impl Book {
    pub fn scopes(&self) -> Vec<i64> {
        self.held.scopes()
    }

    pub fn can_write(&self) -> bool {
        self.held.right >= Right::Edit
    }

    pub fn is_own(&self) -> bool {
        self.held.right == Right::Owner
    }

    pub fn require_write(&self) -> Result<()> {
        if self.can_write() {
            Ok(())
        } else {
            Err(Error::denied())
        }
    }
}
