use std::collections::BTreeMap;
use std::time::Duration;

use acloud::collections::{self, Collection, Kind, Role};
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::mirror;

const WORK_FOR: Duration = Duration::from_millis(1_800);
const SEEN_AGAIN_AFTER: Duration = Duration::from_secs(86_400);

#[derive(Clone)]
pub struct Book {
    pub held: Collection,
    pub mirror: Id,
    pub token: String,
    pub complete: bool,
}

pub struct Books {
    pub all: Vec<Book>,
}

type Row = (Id, String, String, String, bool, Timestamp);

fn view(held: &Collection) -> &'static str {
    match held.role {
        Role::Owner => "own",
        _ => "shared",
    }
}

fn visible() -> Result<Vec<Collection>> {
    let all = collections::all(Kind::AddressBook)?.into_iter();
    Ok(all.filter(|held| held.role >= Role::View).collect())
}

fn known(all: &[Collection]) -> Result<BTreeMap<(String, String), Row>> {
    let ids: Vec<&str> = all.iter().map(|held| held.id.as_str()).collect();
    let rows: Vec<Row> = statement(
        "SELECT id, collection, view, token, complete, seen_at FROM mirror
         WHERE collection = ANY(ARRAY(SELECT jsonb_array_elements_text($1)))",
    )
    .bind(Json(json!(ids)))
    .rows()?;
    let pairs = rows
        .into_iter()
        .map(|row| ((row.1.clone(), row.2.clone()), row));
    Ok(pairs.collect())
}

fn make_missing(all: &[Collection], found: &BTreeMap<(String, String), Row>) -> Result<bool> {
    let missing: Vec<_> = all
        .iter()
        .filter(|held| !found.contains_key(&(held.id.clone(), view(held).to_owned())))
        .map(|held| json!({"collection": held.id, "view": view(held)}))
        .collect();
    if missing.is_empty() {
        return Ok(false);
    }
    statement(
        "INSERT INTO mirror (collection, view, token, complete, round, seen_at)
         SELECT value ->> 'collection', value ->> 'view', '', false, 0, now()
         FROM jsonb_array_elements($1) ON CONFLICT DO NOTHING",
    )
    .bind(Json(json!(missing)))
    .execute()?;
    Ok(true)
}

impl Books {
    pub fn load() -> Result<Self> {
        let mut books = Self::found()?;
        let until = Timestamp::now().plus(WORK_FOR);
        for book in &mut books.all {
            if book.token != book.held.token && Timestamp::now() < until {
                book.complete = mirror::pull(book, None, until)?;
            }
        }
        Ok(books)
    }

    pub fn seen() -> Result<Self> {
        let all = visible()?;
        let mut rows = known(&all)?;
        let books = all.into_iter().filter_map(|held| {
            let (mirror, _, _, token, complete, _) =
                rows.remove(&(held.id.clone(), view(&held).to_owned()))?;
            Some(Book {
                held,
                mirror,
                token,
                complete,
            })
        });
        Ok(Self {
            all: books.collect(),
        })
    }

    fn found() -> Result<Self> {
        let all = visible()?;
        let mut rows = known(&all)?;
        if make_missing(&all, &rows)? {
            rows = known(&all)?;
        }
        let long_ago = Timestamp::now().minus(SEEN_AGAIN_AFTER);
        let mut books = Vec::new();
        for held in all {
            let row = rows.remove(&(held.id.clone(), view(&held).to_owned()));
            let (mirror, _, _, token, complete, seen_at) = row.ok_or_else(Error::not_found)?;
            if seen_at < long_ago {
                statement("UPDATE mirror SET seen_at = now() WHERE id = $1")
                    .bind(mirror)
                    .execute()?;
            }
            books.push(Book {
                held,
                mirror,
                token,
                complete,
            });
        }
        Ok(Self { all: books })
    }

    pub fn is_complete(&self) -> bool {
        self.all.iter().all(|book| book.complete)
    }

    pub fn mirrors(&self) -> Vec<Id> {
        self.all.iter().map(|book| book.mirror).collect()
    }

    pub fn within(&self, book: Option<&str>) -> Result<Vec<Id>> {
        match book.filter(|id| !id.is_empty()) {
            Some(id) => Ok(vec![self.by_id(id)?.mirror]),
            None => Ok(self.mirrors()),
        }
    }

    pub fn by_mirror(&self, mirror: Id) -> Result<&Book> {
        let found = self.all.iter().find(|book| book.mirror == mirror);
        found.ok_or_else(Error::not_found)
    }

    pub fn by_id(&self, id: &str) -> Result<&Book> {
        let found = self.all.iter().find(|book| book.held.id == id);
        found.ok_or_else(Error::not_found)
    }

    pub fn default(&self) -> Result<&Book> {
        let mut own = self.all.iter().filter(|book| book.held.role == Role::Owner);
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
    pub fn can_write(&self) -> bool {
        self.held.role.can_write()
    }

    pub fn is_own(&self) -> bool {
        self.held.role == Role::Owner
    }

    pub fn require_write(&self) -> Result<()> {
        if self.can_write() {
            Ok(())
        } else {
            Err(Error::denied())
        }
    }
}
