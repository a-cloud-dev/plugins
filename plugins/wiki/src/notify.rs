use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::notifications::Notification;
use acloud::prelude::*;

use crate::access::Access;
use crate::tables::WikiPage;

const MOST_SUBJECTS: usize = 9;
const MOST_RECIPIENTS: usize = 500;

fn watchers(text: &'static str, id: Id) -> Result<BTreeSet<String>> {
    let rows: Vec<(String,)> = statement(text).bind(id).rows()?;
    Ok(rows.into_iter().map(|(person,)| person).collect())
}

pub fn page_watchers(page: Id) -> Result<BTreeSet<String>> {
    watchers(
        "SELECT person FROM page_mark WHERE page = $1 AND kind = 'watch'",
        page,
    )
}

pub fn space_watchers(space: Id) -> Result<BTreeSet<String>> {
    watchers(
        "SELECT person FROM space_mark WHERE space = $1 AND kind = 'watch'",
        space,
    )
}

pub fn view_guards(page: Id) -> Result<Vec<Id>> {
    let rows: Vec<(Id,)> =
        statement("SELECT restriction FROM guard WHERE page = $1 AND kind = 'view'")
            .bind(page)
            .rows()?;
    Ok(rows.into_iter().map(|(guard,)| guard).collect())
}

pub fn send(
    access: &Access,
    kind: &str,
    page: &WikiPage,
    title: &str,
    people: &BTreeSet<String>,
) -> Result<()> {
    let people: BTreeSet<String> = people
        .iter()
        .filter(|person| *person != access.me())
        .cloned()
        .collect();
    tell(&access.actor.name, kind, page, title, &people)
}

pub fn tell(
    from: &str,
    kind: &str,
    page: &WikiPage,
    title: &str,
    people: &BTreeSet<String>,
) -> Result<()> {
    tell_more(from, (kind, &[]), page, title, people)
}

pub fn tell_more(
    from: &str,
    (kind, more): (&str, &[(&str, String)]),
    page: &WikiPage,
    title: &str,
    people: &BTreeSet<String>,
) -> Result<()> {
    if people.is_empty() {
        return Ok(());
    }
    let short: String = title.chars().take(150).collect();
    let mut note = Notification::new(
        kind,
        Subject::new("space", page.space),
        format!("/pages/{}", page.id),
    )
    .argument("person", from.to_owned())
    .argument("title", short);
    for (name, value) in more {
        note = note.argument(name, value.clone());
    }
    let guards = view_guards(page.id)?;
    let is_locked = !guards.is_empty();
    let (owner, others): (Vec<String>, Vec<String>) = people
        .iter()
        .cloned()
        .partition(|person| is_locked && *person == page.owner);
    if !owner.is_empty() {
        note.send(&owner)?;
    }
    if guards.len() > MOST_SUBJECTS {
        return Ok(());
    }
    for guard in guards {
        note = note.about(Subject::new("restriction", guard));
    }
    for some in others.chunks(MOST_RECIPIENTS) {
        note.send(some)?;
    }
    Ok(())
}

pub fn shared(from: &str, page: &WikiPage, words: &str, people: &BTreeSet<String>) -> Result<()> {
    let kind = if words.is_empty() { "shared" } else { "note" };
    let more = [("words", words.to_owned())];
    tell_more(from, (kind, &more), page, &page.title, people)
}

pub fn published(
    access: &Access,
    page: &WikiPage,
    title: &str,
    (number, with): (i32, &[String]),
    fresh: &BTreeSet<String>,
    quiet: bool,
) -> Result<()> {
    send(access, "mention", page, title, fresh)?;
    if quiet {
        return Ok(());
    }
    let mut people = space_watchers(page.space)?;
    if number > 1 {
        people.extend(page_watchers(page.id)?);
    } else {
        people.extend(crate::feed::followers(access.me())?);
    }
    people.retain(|person| !fresh.contains(person) && !with.contains(person));
    let kind = if number > 1 { "changed" } else { "added" };
    send(access, kind, page, title, &people)
}
