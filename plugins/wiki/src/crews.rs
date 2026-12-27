use std::collections::BTreeSet;

use acloud::db::attempt;
use acloud::prelude::*;
use acloud::{ErrorKind, directory};

use crate::jobs::CrewWork;
use crate::notify;
use crate::tables::WikiPage;

const AT_ONCE: u32 = 200;

#[acloud::resource("view", "share")]
struct Crew;

pub fn know(me: &str, group: &str) -> Result<()> {
    let party = Grantee::Group(group.to_owned());
    if directory::lookup(std::slice::from_ref(&party))?.is_empty() {
        return Err(Error::not_found());
    }
    let me = Grantee::User(me.to_owned());
    let shares: [(Grantee, &[&str]); 2] = [(me, &["view", "share"]), (party, &["view"])];
    let known = attempt(|| Crew::item(group).register_shared(&shares));
    match known {
        Err(error) if error.kind() == ErrorKind::Conflict => Ok(()),
        known => known,
    }
}

fn members(group: &str) -> Result<BTreeSet<String>> {
    let mut all = BTreeSet::new();
    let mut after: Option<String> = None;
    loop {
        let page = directory::members(group, after.as_deref(), AT_ONCE)?;
        let is_last = page.len() < AT_ONCE as usize;
        after = page.last().map(|person| person.id.clone());
        all.extend(page.into_iter().map(|person| person.id));
        if is_last {
            return Ok(all);
        }
    }
}

pub fn tell(work: &CrewWork) -> Result<()> {
    let page = WikiPage::query()
        .filter(WikiPage::ID.eq(work.page))
        .first()?;
    let Some(page) = page.filter(|page| page.state == "current") else {
        return Ok(());
    };
    let mut people = BTreeSet::new();
    for group in &work.groups {
        match members(group) {
            Err(error) if error.kind() == ErrorKind::Denied => {}
            found => people.extend(found?),
        }
    }
    people.retain(|person| *person != work.from && !work.told.contains(person));
    notify::shared(&work.name, &page, &work.words, &people)
}
