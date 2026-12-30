use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::notifications::Notification;
use acloud::prelude::*;

use crate::access::{Held, Role};
use crate::people::Names;
use crate::tables::Project;

const MOST_TITLE: usize = 150;
const MOST_PEOPLE: usize = 500;

#[data]
pub struct Reader {
    pub id: String,
    pub name: String,
}

pub fn readers(held: &Held) -> Result<Vec<Reader>> {
    let mut people = Project::item(held.project.id).people("view")?;
    people.retain(|person| *person != held.me);
    people.truncate(MOST_PEOPLE);
    let names = Names::of(&people)?;
    let mut found: Vec<Reader> = people
        .into_iter()
        .map(|id| Reader {
            name: names.name(&id),
            id,
        })
        .collect();
    found.sort_by_key(|one| one.name.to_lowercase());
    Ok(found)
}

fn fresh(remark: Id, people: BTreeSet<String>) -> Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    for person in people {
        let made = statement(
            "INSERT INTO mentioned (remark, person) VALUES ($1, $2)
             ON CONFLICT (remark, person) DO NOTHING",
        )
        .bind(remark)
        .bind(person.clone())
        .execute()?;
        if made > 0 {
            found.insert(person);
        }
    }
    Ok(found)
}

pub fn said(
    held: &Held,
    remark: Id,
    thread: Id,
    is_answer: bool,
    mentioned: &[String],
) -> Result<()> {
    if mentioned.is_empty() && !is_answer {
        return Ok(());
    }
    let readers: BTreeSet<String> = Project::item(held.project.id)
        .people("view")?
        .into_iter()
        .filter(|person| *person != held.me)
        .collect();
    let mentioned: BTreeSet<String> = mentioned
        .iter()
        .filter(|person| readers.contains(*person))
        .cloned()
        .collect();
    tell(held, "mention", thread, &fresh(remark, mentioned.clone())?)?;
    if !is_answer {
        return Ok(());
    }
    let wrote: Vec<(String,)> =
        statement("SELECT DISTINCT author FROM remark WHERE id = $1 OR parent = $1")
            .bind(thread)
            .rows()?;
    let others: BTreeSet<String> = wrote
        .into_iter()
        .map(|(person,)| person)
        .filter(|person| readers.contains(person) && !mentioned.contains(person))
        .collect();
    tell(held, "answer", thread, &others)
}

fn tell(held: &Held, kind: &str, thread: Id, people: &BTreeSet<String>) -> Result<()> {
    if people.is_empty() {
        return Ok(());
    }
    let people: Vec<String> = people.iter().take(MOST_PEOPLE).cloned().collect();
    let path = format!("/projects/{}?remark={thread}", held.project.id);
    send(held, kind, path, &people)
}

pub fn given(held: &Held, to: &str) -> Result<()> {
    let path = format!("/projects/{}", held.project.id);
    send(held, "given", path, &[to.to_owned()])
}

pub fn wish(held: &Held) -> Result<()> {
    if held.role >= Role::Edit {
        return Ok(());
    }
    let made = statement(
        "INSERT INTO wish (project, person, at) VALUES ($1, $2, now())
         ON CONFLICT (tenant, project, person) DO UPDATE SET at = excluded.at
         WHERE wish.at < now() - interval '1 day'",
    )
    .bind(held.project.id)
    .bind(held.me.clone())
    .execute()?;
    if made == 0 {
        return Ok(());
    }
    let path = format!("/projects/{}?shares=true", held.project.id);
    send(
        held,
        "wish",
        path,
        std::slice::from_ref(&held.project.owner),
    )
}

fn send(held: &Held, kind: &str, path: String, people: &[String]) -> Result<()> {
    let title: String = held.project.title.chars().take(MOST_TITLE).collect();
    Notification::new(kind, Subject::new("project", held.project.id), path)
        .argument("person", Names::of([&held.me])?.name(&held.me))
        .argument("title", title)
        .send(people)
        .map(drop)
}
