use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::prelude::*;

use crate::office;
use crate::store::{self, Turn};
use crate::tables::{Connected, NewConnected};

const MARK: &str = "mailbox:";

pub fn owner(id: Id) -> String {
    format!("{MARK}{id}")
}

pub fn is_connected(owner: &str) -> bool {
    owner.starts_with(MARK)
}

pub fn add(address: &str) -> Result<Id> {
    let me = me()?;
    if me.is_service || me.is_anonymous {
        return Err(Error::denied());
    }
    let made = Connected::insert(NewConnected {
        person: me.id,
        address: address.to_owned(),
        made_at: Timestamp::now(),
    })?;
    crate::prefs::load(&owner(made.id))?;
    Ok(made.id)
}

pub fn of(owner: &str) -> Result<Option<Connected>> {
    let id = owner.strip_prefix(MARK).and_then(|id| id.parse().ok());
    id.map_or(Ok(None), |id: Id| Connected::find(id))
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

pub fn owners(person: &str) -> Result<Vec<String>> {
    let all = Connected::query().filter(Connected::PERSON.eq(person.to_owned()));
    Ok(all.all()?.into_iter().map(|row| owner(row.id)).collect())
}

pub fn arrive(owner: &str, mail: Blob) -> Result<()> {
    office::deliver(&Turn::take(owner)?, &store::prepare(mail)?, "")
}

pub fn forget(person: &str) -> Result<Vec<String>> {
    let gone = statement("DELETE FROM connected WHERE person = $1 RETURNING id")
        .bind(person.to_owned())
        .rows::<(i64,)>()?;
    Ok(gone.into_iter().map(|(id,)| owner(id.into())).collect())
}
