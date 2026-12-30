use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::{Subject, live};

mod again;
mod heirs;
mod put;
mod rights;
mod round;
mod rows;
mod sheets;
mod texts;
mod tie;
mod turns;
mod work;
mod write;

pub use heirs::{
    discard, free, give, has_private, is_empty, is_still_of, left_by, part_off, said_of,
    without_side,
};
pub use rights::{Party, Right, grant, leave, revoke, shares};
pub use round::{Head, Round, changes, holding, named};
pub use sheets::{Condition, Fault, Kept, LARGEST_CARD, Outcome, Transfer, put, remove, transfer};
pub use texts::{Held, held, ids, read};
pub use turns::forget_old;
pub use write::{Changes, Version};

const MOST_BOOKS: i64 = 100;
const USUAL: &str = "contacts";
const USUAL_NAME: &str = "Contacts";

#[derive(Clone)]
pub struct Shelf {
    pub id: String,
    pub uri: String,
    pub address: String,
    pub name: String,
    pub description: String,
    pub colour: String,
    pub right: Right,
    pub owner: String,
    pub owner_name: String,
    pub is_default: bool,
    pub token: String,
    key: Id,
}

pub struct Face {
    pub name: String,
    pub description: String,
    pub colour: String,
}

type Row = (
    Id,
    String,
    String,
    String,
    String,
    String,
    bool,
    i64,
    bool,
    String,
);

fn found(person: &str) -> Result<Vec<Shelf>> {
    let held = rights::held()?;
    let ids: Vec<Id> = held.keys().copied().collect();
    let rows: Vec<Row> = statement(
        "SELECT id, owner, uri, name, description, colour, usual, turn,
           EXISTS (SELECT 1 FROM private_side p WHERE p.book = address_book.id AND p.ready),
           address
         FROM address_book WHERE owner = $1 OR id = ANY(cast(cast($2 AS text) AS bigint[]))
         ORDER BY owner <> $1, usual DESC, id",
    )
    .bind(person.to_owned())
    .bind(crate::text::id_list(&ids))
    .rows()?;
    let own = rows
        .iter()
        .filter(|row| row.1 == person)
        .map(|row| (row.0, row.8));
    tie::mend(own, &held)?;
    let owners: Vec<String> = rows.iter().map(|row| row.1.clone()).collect();
    let names = names(owners)?;
    let shelves = rows.into_iter().map(|row| {
        let (key, owner, uri, name, description, colour, usual, turn, _, address) = row;
        let given = held.get(&key).copied().unwrap_or(Right::Unknown);
        Shelf {
            id: key.to_string(),
            uri,
            address,
            name,
            description,
            colour,
            right: if owner == person { Right::Owner } else { given },
            owner_name: names.get(&owner).cloned().unwrap_or_default(),
            owner,
            is_default: usual,
            token: turn.to_string(),
            key,
        }
    });
    Ok(shelves.collect())
}

fn names(mut ids: Vec<String>) -> Result<BTreeMap<String, String>> {
    ids.sort_unstable();
    ids.dedup();
    let people = acloud::people(&ids)?.into_iter();
    Ok(people.map(|person| (person.id, person.name)).collect())
}

pub fn readable() -> Result<Vec<Shelf>> {
    let person = me()?.id;
    let all = found(&person)?;
    if all.iter().any(|shelf| shelf.is_usual_of(&person)) {
        return Ok(all);
    }
    make(&person, USUAL, Face::from(USUAL_NAME), true)?;
    found(&person)
}

fn make(owner: &str, uri: &str, face: Face, usual: bool) -> Result<Option<Id>> {
    let made: Option<(Id,)> = statement(
        "INSERT INTO address_book
           (owner, uri, name, description, colour, usual, turn, floor, sheets, noted, made_at)
         VALUES ($1, $2, $3, $4, $5, $6, 0, 0, 0, $7, now())
         ON CONFLICT DO NOTHING RETURNING id",
    )
    .bind(owner.to_owned())
    .bind(uri.to_owned())
    .bind(face.name)
    .bind(face.description)
    .bind(face.colour)
    .bind(usual)
    .bind(crate::renew::RENEWED)
    .one()?;
    if let Some((id,)) = made {
        tie::made(id)?;
    }
    Ok(made.map(|(id,)| id))
}

fn subject(book: Id) -> Subject {
    Subject::new("shelf", book)
}

pub fn create(face: Face) -> Result<String> {
    Ok(create_at(&Uuid::random().to_string(), face)?)
}

pub fn create_at(uri: &str, face: Face) -> Outcome<String> {
    let person = me()?.id;
    let held: Option<(i64,)> =
        statement("SELECT count(*) FROM address_book WHERE owner = $1 AND NOT usual")
            .bind(person.clone())
            .one()?;
    if held.is_some_and(|(count,)| count + 1 >= MOST_BOOKS) {
        return Err(Fault::Full("a person has at most 100 address books"));
    }
    let made = make(&person, uri, face, false)?;
    Ok(made.ok_or(Fault::Exists)?.to_string())
}

pub fn update(shelf: &Shelf, face: Face) -> Result<()> {
    shelf.require(Right::Manage)?;
    statement("UPDATE address_book SET name = $2, description = $3, colour = $4 WHERE id = $1")
        .bind(shelf.key)
        .bind(face.name)
        .bind(face.description)
        .bind(face.colour)
        .execute()?;
    live::changed(shelf.subject())
}

pub fn delete(shelf: &Shelf) -> Result<()> {
    shelf.require(Right::Owner)?;
    if shelf.is_default {
        return Err(Error::denied());
    }
    tie::gone(shelf.key)?;
    live::changed(shelf.subject())
}

impl From<&str> for Face {
    fn from(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            description: String::new(),
            colour: String::new(),
        }
    }
}

impl Shelf {
    pub fn subject(&self) -> Subject {
        subject(self.key)
    }

    pub fn scopes(&self) -> Vec<i64> {
        match self.right {
            Right::Owner => vec![self.key.get(), -self.key.get()],
            _ => vec![self.key.get()],
        }
    }

    pub fn takes_private(&self) -> bool {
        !self.owner.is_empty()
    }

    fn is_usual_of(&self, person: &str) -> bool {
        self.is_default && self.owner == person
    }

    fn require(&self, right: Right) -> Result<()> {
        if self.right >= right {
            Ok(())
        } else {
            Err(Error::denied())
        }
    }
}
