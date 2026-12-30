use acloud::ErrorKind;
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

fn manager(holders: &[PersonActions]) -> Option<&str> {
    let managing = holders
        .iter()
        .filter(|one| one.actions.iter().any(|may| may == MANAGES));
    managing
        .max_by_key(|one| one.actions.len())
        .map(|one| one.person.as_str())
}

pub fn manages(calendar: &Calendar, person: &str) -> Result<bool> {
    let held = holders(calendar)?.unwrap_or_default();
    Ok(held
        .iter()
        .any(|one| one.person == person && one.actions.iter().any(|may| may == MANAGES)))
}

pub fn settle(id: Id) -> Result<()> {
    let Some(calendar) = Calendar::find(id)? else {
        return Ok(());
    };
    let Some(held) = holders(&calendar)? else {
        acloud::log::warn!("calendar {id} is unknown to the server and is kept");
        return Ok(());
    };
    if held.is_empty() {
        return store::drop_calendar(id);
    }
    let Some(person) = manager(&held) else {
        let users: Vec<Grantee> = held
            .into_iter()
            .map(|one| Grantee::User(one.person))
            .collect();
        return store::orphan(id, &users);
    };
    store::taken(id)?;
    store::give_calendar(id, person)
}
