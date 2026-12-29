mod account;
mod copies;
mod folders;
pub mod pages;
mod providers;
mod queue;
mod rest;
mod visits;

use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::prelude::*;

use crate::category;
use crate::office;
use crate::posting;
use crate::store::{self, Turn};
use crate::tables::Connected;

pub use account::{AccountRow, OUTLET, OUTLET_PORTS, PORT, REACH, outlet_key, outlet_login, rows};
pub use copies::{
    Brought, Signs, Window, bring, compare, flags, lies_in_sent, skip, stumble, tidy,
};
pub use folders::{Counted, Laid, Looked, done, lay, look, windows};
pub use providers::{Known, by_servers, outlet};
pub use queue::{FIRST_LOOK, Outcome, Task, claim, hold, hurry, look_soon, settle};
pub use rest::sweep;
pub use visits::{goes_on, release};

const MARK: &str = "mailbox:";
const ON: &str = "on";
const OWN: &str = "own";

#[data]
#[derive(Clone)]
pub struct At {
    pub id: i64,
    pub round: i64,
    pub folder: i64,
}

#[derive(Settings)]
struct Options {
    #[setting(default = "off")]
    mailboxes: String,
}

pub fn is_allowed() -> Result<bool> {
    Ok(Options::load()?.mailboxes == OWN)
}

pub fn owner(id: Id) -> String {
    format!("{MARK}{id}")
}

pub fn is_connected(owner: &str) -> bool {
    owner.starts_with(MARK)
}

pub fn of(owner: &str) -> Result<Option<Connected>> {
    let id = owner.strip_prefix(MARK).and_then(|id| id.parse().ok());
    id.map_or(Ok(None), |id: Id| Connected::find(id))
}

pub fn is_new_to(owner: &str) -> Result<bool> {
    Ok(of(owner)?.is_some_and(|row| !row.acquainted))
}

pub fn acquaint(id: i64, round: i64) -> Result<bool> {
    let row = hold(id, round)?;
    if !row.acquainted {
        statement("UPDATE connected SET acquainted = true WHERE id = $1")
            .bind(id)
            .execute()?;
    }
    category::settle(&owner(row.id))
}

pub fn open_to(person: &str, id: Id) -> Result<String> {
    let found = Connected::find(id)?.filter(|row| row.person == person && row.state == ON);
    match is_allowed()? {
        true => found.map(|row| owner(row.id)).ok_or_else(Error::not_found),
        false => Err(Error::not_found()),
    }
}

pub fn person_of(owner: &str) -> Result<String> {
    if !is_connected(owner) {
        return Ok(owner.to_owned());
    }
    let found = of(owner)?.ok_or_else(Error::not_found)?;
    Ok(found.person)
}

pub fn page(owner: &str, place: &str, talk: impl std::fmt::Display) -> String {
    let whose = owner
        .strip_prefix(MARK)
        .map_or_else(String::new, |id| format!("box={id}&"));
    format!("/?{whose}in={place}&open={talk}")
}

pub fn all(person: &str) -> Result<Vec<Connected>> {
    let all = Connected::query().filter(Connected::PERSON.eq(person.to_owned()));
    all.order_by("id").all()
}

pub fn open(person: &str) -> Result<Vec<Connected>> {
    if !is_allowed()? {
        return Ok(Vec::new());
    }
    let mut open = all(person)?;
    open.retain(|row| row.state == ON);
    Ok(open)
}

pub fn owners(person: &str) -> Result<Vec<String>> {
    Ok(open(person)?.into_iter().map(|row| owner(row.id)).collect())
}

pub fn arrive(owner: &str, mail: Blob) -> Result<()> {
    office::deliver(&Turn::take(owner)?, &store::prepare(mail)?, "")
}

pub fn forget(person: &str) -> Result<Vec<String>> {
    for row in all(person)? {
        posting::clear(row.id)?;
    }
    let gone = statement("DELETE FROM connected WHERE person = $1 RETURNING id")
        .bind(person.to_owned())
        .rows::<(i64,)>()?;
    Ok(gone.into_iter().map(|(id,)| owner(id.into())).collect())
}
