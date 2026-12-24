use std::collections::BTreeSet;

use acloud::prelude::*;

use crate::access::Access;
use crate::language::refuse;
use crate::names::{Names, PersonRef};
use crate::notify;
use crate::restrictions;
use crate::social::{self, Mark};
use crate::tables::{Space, WikiPage};

const MOST_SHOWN: usize = 100;

#[data]
pub struct Watchers {
    pub page: Vec<PersonRef>,
    pub space: Vec<PersonRef>,
    pub more: usize,
}

#[data]
pub struct WatchInput {
    pub person: String,
    pub on: bool,
}

fn who_see(page: &WikiPage, people: &[String]) -> Result<BTreeSet<String>> {
    let space = Space::item(page.space);
    let mut found: BTreeSet<String> = space.who_may("view", people)?.into_iter().collect();
    let guards = notify::view_guards(page.id)?;
    if guards.is_empty() {
        return Ok(found);
    }
    let mut always: BTreeSet<String> = space.who_may("share", people)?.into_iter().collect();
    always.insert(page.owner.clone());
    for guard in guards {
        let named = restrictions::holders(guard, people)?;
        found.retain(|person| always.contains(person) || named.contains(person));
    }
    Ok(found)
}

pub fn list(access: &Access, id: Id) -> Result<Watchers> {
    let page = access.editable(id)?.page;
    let own = notify::page_watchers(id)?;
    let all: Vec<String> = notify::space_watchers(page.space)?
        .union(&own)
        .cloned()
        .collect();
    let mut told = who_see(&page, &all)?.into_iter().collect::<Vec<_>>();
    let more = told.len().saturating_sub(MOST_SHOWN);
    told.truncate(MOST_SHOWN);
    let names = Names::of(&told)?;
    let mut people: Vec<PersonRef> = told.iter().map(|one| names.person(one)).collect();
    people.sort_by_key(|one| one.name.to_lowercase());
    let (page, space) = people.into_iter().partition(|one| own.contains(&one.id));
    Ok(Watchers { page, space, more })
}

pub fn set(access: &Access, id: Id, input: &WatchInput) -> Result<()> {
    let page = access.editable(id)?.page;
    if !input.on {
        return social::mark_for(&input.person, id, Mark::Watch, false);
    }
    let person = [input.person.clone()];
    if page.published.is_none() || !who_see(&page, &person)?.contains(&input.person) {
        return Err(refuse(
            "This person may not see the page",
            "Diese Person darf die Seite nicht sehen",
        ));
    }
    if notify::page_watchers(id)?.contains(&input.person) {
        return Ok(());
    }
    social::mark_for(&input.person, id, Mark::Watch, true)?;
    notify::send(access, "watching", &page, &page.title, &person.into())
}
