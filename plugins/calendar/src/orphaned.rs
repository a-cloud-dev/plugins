use acloud::ErrorKind;
use acloud::farewell::Thing;
use acloud::prelude::*;
use acloud::sharing::{Grantee, PersonActions};

use crate::store::{self, Calendar};
use crate::work::jobs;

const MANAGES: &str = "share";

pub fn gone(grantee: &Grantee) -> Result<()> {
    store::without(grantee)?.into_iter().try_for_each(queue)
}

pub fn queue(calendar: Id) -> Result<()> {
    let id = calendar.to_string();
    jobs::SETTLE.key(&id).enqueue(&id)
}

fn holders(calendar: &Calendar) -> Result<Option<Vec<PersonActions>>> {
    match calendar.resource().people_and_actions() {
        Err(why) if why.kind() == ErrorKind::NotFound => Ok(None),
        found => Ok(Some(
            found?
                .into_iter()
                .filter(|one| one.person != calendar.owner)
                .collect(),
        )),
    }
}

fn managers(holders: &[PersonActions]) -> impl Iterator<Item = &str> {
    holders
        .iter()
        .filter(|one| one.actions.iter().any(|may| may == MANAGES))
        .map(|one| one.person.as_str())
}

pub fn manages(calendar: &Calendar, person: &str) -> Result<bool> {
    let held = holders(calendar)?.unwrap_or_default();
    Ok(managers(&held).any(|one| one == person))
}

pub fn keep(calendar: &Calendar, held: Option<&Thing>) -> Result<()> {
    let shares = held.into_iter().flat_map(|held| held.shares.iter());
    let grantees: Vec<Grantee> = shares.clone().map(|share| share.grantee.clone()).collect();
    store::orphan(calendar.id, &grantees)?;
    for share in shares.filter(|share| share.actions.iter().any(|may| may == MANAGES)) {
        store::appointed(calendar.id, &share.grantee)?;
    }
    let holding = holders(calendar)?.unwrap_or_default();
    managers(&holding)
        .map(|person| Grantee::User(person.to_owned()))
        .try_for_each(|person| store::appointed(calendar.id, &person))
}

pub fn settle(id: Id) -> Result<()> {
    if !store::is_orphan(id)? {
        return Ok(());
    }
    let Some(calendar) = Calendar::find(id)? else {
        return Ok(());
    };
    let Some(held) = holders(&calendar)? else {
        acloud::log::warn!("calendar {id} is unknown to the server and is kept");
        return Ok(());
    };
    let mut managing = managers(&held);
    let (Some(person), None) = (managing.next(), managing.next()) else {
        return Ok(());
    };
    if store::was_appointed(id, person)? {
        return Ok(());
    }
    store::taken(id)?;
    store::give_calendar(id, person)?;
    crate::find::queue(id)
}
