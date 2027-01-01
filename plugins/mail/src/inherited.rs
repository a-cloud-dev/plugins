use acloud::db::{save, statement};
use acloud::farewell::{Farewell, GivenTo, Thing};
use acloud::prelude::*;
use acloud::{ErrorKind, Standing, log};

use crate::mailbox::{self, Folders};
use crate::store;
use crate::tables::{Inherited, NewInherited, Preference};
use crate::{connected, hooks, outbox, prefs, snooze};

const MARK: &str = "left";

const ACTS_BY_ITSELF: [&str; 14] = [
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
    "DELETE FROM mute WHERE person = $1",
    "DELETE FROM lesson WHERE person = $1",
    "DELETE FROM weight WHERE person = $1",
    "UPDATE preference SET index_token = '', index_place = '', indexed_all = false,
     notices = 'main', reminders = false WHERE person = $1",
];

pub fn all(person: &str) -> Result<Vec<Inherited>> {
    if person == store::NOBODY {
        return Ok(Vec::new());
    }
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
    let found = Inherited::find(id)?.filter(|row| person != store::NOBODY && row.person == person);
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
    prefs::set_aside(&row.owner)?;
    hooks::clear(row.owner)?;
    prefs::let_go_of_aside()
}

enum Next {
    Person(String),
    Locked,
    Deleted,
}

fn next(gone: &Farewell) -> Result<Next> {
    let to = match gone.given_to()? {
        GivenTo::Person(to) => to,
        GivenTo::TeamFolder(_) => return Ok(Next::Locked),
        _ => return Ok(Next::Deleted),
    };
    let standing = acloud::standing_of(&[&to])?;
    Ok(match standing.contains(&Standing::Gone) {
        true => Next::Locked,
        false => Next::Person(to),
    })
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

fn forget_drafts(owner: &str) -> Result<()> {
    statement("DELETE FROM writing WHERE person = $1")
        .bind(owner.to_owned())
        .execute()?;
    loop {
        let drafts = store::forget_drafts(owner)?;
        if drafts.is_empty() {
            return Ok(());
        }
        let drafts: Vec<String> = drafts.iter().map(i64::to_string).collect();
        crate::index::forget(&drafts)?;
        save()?;
    }
}

fn hand_on(owner: &str, to: &str) -> Result<()> {
    quiet(owner)?;
    forget_drafts(owner)?;
    if let Some(row) = of(owner)? {
        let person = to.to_owned();
        return Inherited { person, ..row }.update().map(drop);
    }
    let address = store::addresses(owner)?.into_iter().next();
    if address.is_none() && !has_mail(owner)? {
        return end(owner.to_owned());
    }
    Inherited::insert(NewInherited {
        owner: owner.to_owned(),
        person: to.to_owned(),
        address: address.unwrap_or_default(),
    })
    .map(drop)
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
    prefs::drop_aside(id)?;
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
    let next = next(gone)?;
    for row in connected::all(person)? {
        connected::end(&row)?;
        save()?;
    }
    connected::forget_visits(person)?;
    let mut left = owners(person)?;
    if of(person)?.is_none() {
        left.push(person.to_owned());
    }
    for owner in left {
        match &next {
            Next::Person(to) => hand_on(&owner, to)?,
            Next::Locked => hand_on(&owner, store::NOBODY)?,
            Next::Deleted => end(owner)?,
        }
        save()?;
    }
    let heir = match &next {
        Next::Person(to) => Some(to.as_str()),
        _ => None,
    };
    let things = gone.things()?;
    things
        .iter()
        .try_for_each(|thing| settle(gone, thing, heir))?;
    heir.map_or(Ok(()), |to| acloud::live::changed(hooks::boxes(to)))
}
