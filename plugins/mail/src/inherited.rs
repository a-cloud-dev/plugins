use acloud::db::statement;
use acloud::farewell::{Farewell, GivenTo, Thing};
use acloud::prelude::*;
use acloud::{ErrorKind, Standing, log};

use crate::mailbox::{self, Folders};
use crate::store;
use crate::tables::{Inherited, NewInherited, Preference};
use crate::{connected, hooks, outbox, snooze};

const MARK: &str = "left";

const ACTS_BY_ITSELF: [&str; 11] = [
    "DELETE FROM filter WHERE person = $1",
    "DELETE FROM rule WHERE person = $1",
    "DELETE FROM destination WHERE person = $1",
    "DELETE FROM farewell WHERE person = $1",
    "DELETE FROM manner WHERE person = $1",
    "DELETE FROM replied WHERE person = $1",
    "DELETE FROM template WHERE person = $1",
    "DELETE FROM signature WHERE person = $1",
    "DELETE FROM searched WHERE person = $1",
    "DELETE FROM outgoing WHERE person = $1",
    "UPDATE preference SET index_token = '', index_place = '', indexed_all = false
     WHERE person = $1",
];

pub fn all(person: &str) -> Result<Vec<Inherited>> {
    let all = Inherited::query().filter(Inherited::PERSON.eq(person.to_owned()));
    all.order_by("id").all()
}

pub fn owners(person: &str) -> Result<Vec<String>> {
    Ok(all(person)?.into_iter().map(|row| row.owner).collect())
}

fn of(owner: &str) -> Result<Option<Inherited>> {
    Inherited::query()
        .filter(Inherited::OWNER.eq(owner.to_owned()))
        .first()
}

pub fn person_of(owner: &str) -> Result<String> {
    Ok(of(owner)?.map_or_else(|| owner.to_owned(), |row| row.person))
}

pub fn key(id: Id) -> String {
    format!("{MARK}{id}")
}

pub fn key_of(owner: &str) -> Result<Option<String>> {
    Ok(of(owner)?.map(|row| key(row.id)))
}

fn owned(person: &str, id: Id) -> Result<Inherited> {
    let found = Inherited::find(id)?.filter(|row| row.person == person);
    found.ok_or_else(Error::not_found)
}

pub fn open_to(person: &str, key: &str) -> Result<Option<String>> {
    let Some(id) = key.strip_prefix(MARK) else {
        return Ok(None);
    };
    let id = id.parse().map_err(|_| Error::not_found())?;
    owned(person, id).map(|row| Some(row.owner))
}

pub fn remove(id: Id) -> Result<()> {
    let row = owned(&me()?.id, id)?;
    Inherited::delete(row.id)?;
    acloud::live::changed(hooks::boxes(&row.person))?;
    hooks::clear(row.owner)
}

fn heir(gone: &Farewell) -> Result<Option<String>> {
    let GivenTo::Person(to) = gone.given_to()? else {
        return Ok(None);
    };
    let standing = acloud::standing_of(&[&to])?;
    Ok((!standing.contains(&Standing::Gone)).then_some(to))
}

fn has_mail(owner: &str) -> Result<bool> {
    let found = statement("SELECT 1 FROM letter WHERE person = $1 LIMIT 1")
        .bind(owner.to_owned())
        .one::<(i32,)>()?;
    Ok(found.is_some())
}

fn call_back(owner: &str) -> Result<()> {
    let waiting = statement(
        "SELECT o.submission FROM outgoing o JOIN parcel p ON cast(p.id AS text) = o.submission
         WHERE o.person = $1 AND p.state = 'waiting'",
    );
    for (submission,) in waiting.bind(owner.to_owned()).rows::<(String,)>()? {
        outbox::cancel(owner, &submission)?;
    }
    statement("DELETE FROM parcel WHERE person = $1 AND state = 'waiting'")
        .bind(owner.to_owned())
        .execute()
        .map(|_| ())
}

fn quiet(owner: &str) -> Result<()> {
    crate::import::forget(owner)?;
    mailbox::on_behalf_of(owner, || {
        call_back(owner)?;
        snooze::end_all(owner, &Folders::load()?)
    })?;
    ACTS_BY_ITSELF
        .into_iter()
        .try_for_each(|text| statement(text).bind(owner.to_owned()).execute().map(|_| ()))
}

fn hand_on(owner: &str, to: &str) -> Result<()> {
    let known = statement("UPDATE inherited SET person = $2 WHERE owner = $1")
        .bind(owner.to_owned())
        .bind(to.to_owned())
        .execute()?;
    quiet(owner)?;
    if known == 0 {
        let address = store::addresses(owner)?.into_iter().next();
        Inherited::insert(NewInherited {
            owner: owner.to_owned(),
            person: to.to_owned(),
            address: address.unwrap_or_default(),
        })?;
    }
    acloud::live::changed(hooks::boxes(to))
}

fn end(owner: String) -> Result<()> {
    statement("DELETE FROM inherited WHERE owner = $1")
        .bind(owner.clone())
        .execute()?;
    hooks::clear(owner)
}

fn settle(gone: &Farewell, thing: &Thing, heir: Option<&str>) -> Result<()> {
    let id: Id = thing.id.parse()?;
    let kept = match (Preference::find(id)?, heir) {
        (Some(row), Some(to)) if of(&row.person)?.is_some() => Some(to),
        _ => None,
    };
    let done = match kept {
        Some(to) => gone.hand_over(thing, to),
        None => gone.unregister(thing),
    };
    match done {
        Err(why) if matches!(why.kind(), ErrorKind::Conflict | ErrorKind::Denied) => {
            log::warn!("{} is left to the server: {}", thing.id, why.message());
            Ok(())
        }
        done => done,
    }
}

pub fn part(gone: &Farewell) -> Result<()> {
    let person = gone.person();
    let heir = heir(gone)?;
    for row in connected::all(person)? {
        connected::end(&row)?;
    }
    let mut left = owners(person)?;
    left.push(person.to_owned());
    for owner in left {
        match &heir {
            Some(to) if has_mail(&owner)? => hand_on(&owner, to)?,
            _ => end(owner)?,
        }
    }
    let things = gone.things()?;
    things
        .iter()
        .try_for_each(|thing| settle(gone, thing, heir.as_deref()))
}
