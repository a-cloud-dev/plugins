use std::collections::BTreeSet;

use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::language::refuse;
use crate::letting::missing;
use crate::names::Names;
use crate::notify;
use crate::tables::{Space, WikiPage};

const MOST_PEOPLE: usize = 20;
const MOST_WORDS: usize = 300;

#[data]
pub struct ShareInput {
    pub people: BTreeSet<String>,
    #[serde(default)]
    pub words: String,
    #[serde(default)]
    pub role: Option<Role>,
}

#[data]
pub struct Door {
    pub is_open: bool,
    pub may_open: bool,
    pub is_closed_above: bool,
    pub space: Option<String>,
    pub pages: Vec<String>,
}

pub fn door(access: &Access, id: Id, person: &str) -> Result<Door> {
    let page = access.page(id, Role::View)?.page;
    let missing = missing(access, &page, person)?;
    let space = match missing.space {
        true => Some(Space::get(page.space)?.name),
        false => None,
    };
    let is_open = missing.is_nothing();
    let may_open = missing.may_be_given(access, &page);
    let (known, closed): (Vec<_>, Vec<_>) = missing
        .pages
        .into_iter()
        .partition(|(id, _)| access.page(*id, Role::View).is_ok());
    Ok(Door {
        is_open,
        may_open,
        is_closed_above: !closed.is_empty(),
        space,
        pages: known.into_iter().map(|(_, title)| title).collect(),
    })
}

fn let_in(
    access: &Access,
    page: &WikiPage,
    (people, role): (&BTreeSet<String>, Option<Role>),
) -> Result<()> {
    let mut blind = Vec::new();
    for person in people {
        let missing = missing(access, page, person)?;
        if !missing.is_nothing() {
            blind.push((person, missing));
        }
    }
    let can = blind.iter().all(|(_, one)| one.may_be_given(access, page));
    let role = role.filter(|role| *role != Role::Admin && can);
    if let Some(role) = role {
        for (person, missing) in &blind {
            missing.let_in(access, page, (person, role))?;
        }
        return Ok(());
    }
    if blind.is_empty() {
        return Ok(());
    }
    let names = Names::of(people)?;
    let blind: Vec<String> = blind.iter().map(|(one, _)| names.name(one)).collect();
    let names = blind.join(", ");
    Err(refuse(
        &format!("Not allowed to see this page: {names}. Nobody was told yet"),
        &format!("Darf diese Seite nicht sehen: {names}. Es wurde noch niemand benachrichtigt"),
    ))
}

pub fn share(access: &Access, id: Id, input: ShareInput) -> Result<()> {
    let page = access.page(id, Role::View)?.page;
    if page.published.is_none() || page.state != "current" {
        return Err(refuse(
            "Publish the page before you share it",
            "Veröffentliche die Seite, bevor du sie teilst",
        ));
    }
    let mut people = input.people;
    people.remove(access.me());
    if people.is_empty() || people.len() > MOST_PEOPLE {
        return Err(refuse(
            "Choose one to 20 people",
            "Wähle eine bis 20 Personen",
        ));
    }
    let_in(access, &page, (&people, input.role))?;
    let words = input.words.split_whitespace().collect::<Vec<_>>().join(" ");
    let words: String = words.chars().take(MOST_WORDS).collect();
    let kind = if words.is_empty() { "shared" } else { "note" };
    let more = [("words", words)];
    let title = page.title.clone();
    notify::tell_more(&access.actor.name, (kind, &more), &page, &title, &people)
}
