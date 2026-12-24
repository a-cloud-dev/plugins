use std::collections::BTreeSet;

use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::language::refuse;
use crate::names::Names;
use crate::notify;
use crate::tables::WikiPage;

const MOST_PEOPLE: usize = 20;
const MOST_WORDS: usize = 300;

#[data]
pub struct ShareInput {
    pub people: BTreeSet<String>,
    #[serde(default)]
    pub words: String,
}

fn without_right(page: &WikiPage, people: &BTreeSet<String>) -> Result<Vec<String>> {
    let names = Names::of(people)?;
    let mut found = Vec::new();
    for person in people {
        let theirs = Access::of_author(person, "", page)?;
        if theirs.page_role(page)?.is_none() {
            found.push(names.name(person));
        }
    }
    Ok(found)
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
    let blind = without_right(&page, &people)?;
    if !blind.is_empty() {
        let names = blind.join(", ");
        return Err(refuse(
            &format!("Not allowed to see this page: {names}. Nobody was told yet"),
            &format!("Darf diese Seite nicht sehen: {names}. Es wurde noch niemand benachrichtigt"),
        ));
    }
    let words = input.words.split_whitespace().collect::<Vec<_>>().join(" ");
    let words: String = words.chars().take(MOST_WORDS).collect();
    let kind = if words.is_empty() { "shared" } else { "note" };
    let more = [("words", words)];
    let title = page.title.clone();
    notify::tell_more(&access.actor.name, (kind, &more), &page, &title, &people)
}
