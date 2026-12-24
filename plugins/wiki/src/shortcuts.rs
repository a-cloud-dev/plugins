use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::language::refuse;
use crate::live;
use crate::tables::WikiPage;

const MOST: usize = 20;
const BEHIND: i32 = 100;

#[derive(Table)]
#[table(unique(space, page))]
pub struct Shortcut {
    pub id: Id,
    #[references(Space, on_delete = cascade)]
    pub space: Id,
    #[references(WikiPage, on_delete = cascade)]
    #[index]
    pub page: Id,
    pub position: i32,
}

#[data]
pub struct ShortcutInput {
    pub on: bool,
    #[serde(default)]
    pub before: Option<Id>,
}

#[data]
#[derive(Clone)]
pub struct ShortcutView {
    pub page: Id,
    pub title: String,
    pub emoji: String,
}

pub fn list(access: &Access, space: Id) -> Result<Vec<ShortcutView>> {
    let rows: Vec<(Id, String, String)> = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji FROM shortcut c JOIN wiki_page p ON p.id = c.page
             WHERE c.space = $5 AND p.published IS NOT NULL AND p.state = 'current' AND ",
            crate::may_see!(),
            " ORDER BY c.position, c.id"
        ))
        .bind(space)
        .rows()?;
    let shown = rows
        .into_iter()
        .map(|(page, title, emoji)| ShortcutView { page, title, emoji });
    Ok(shown.collect())
}

fn all(space: Id) -> Result<Vec<Id>> {
    let rows: Vec<(Id,)> =
        statement("SELECT page FROM shortcut WHERE space = $1 ORDER BY position, id")
            .bind(space)
            .rows()?;
    Ok(rows.into_iter().map(|(page,)| page).collect())
}

fn check(access: &Access, page: Id) -> Result<()> {
    let found = access.page(page, Role::View)?;
    found.require_current()?;
    if found.page.published.is_none() {
        return Err(refuse(
            "Publish the page first",
            "Veröffentliche die Seite zuerst",
        ));
    }
    Ok(())
}

pub fn set(access: &Access, space: Id, page: Id, input: &ShortcutInput) -> Result<()> {
    access.require_open_space(space, Role::Admin)?;
    let mut held = all(space)?;
    let is_new = !held.contains(&page);
    held.retain(|one| *one != page);
    if input.on {
        if is_new {
            check(access, page)?;
        }
        if held.len() >= MOST {
            return Err(refuse(
                "A space has at most 20 shortcuts",
                "Ein Bereich hat höchstens 20 Schnelllinks",
            ));
        }
        let next = held.iter().position(|one| Some(*one) == input.before);
        held.insert(next.unwrap_or(held.len()), page);
    }
    write(space, &held)?;
    live::tree_changed(space)
}

fn write(space: Id, pages: &[Id]) -> Result<()> {
    statement("DELETE FROM shortcut WHERE space = $1")
        .bind(space)
        .execute()?;
    let rows = pages.iter().enumerate().map(|(position, page)| {
        Ok(NewShortcut {
            space,
            page: *page,
            position: i32::try_from(position)?,
        })
    });
    let rows = rows.collect::<Result<Vec<_>>>()?;
    if !rows.is_empty() {
        Shortcut::insert_all(rows)?;
    }
    Ok(())
}

pub fn place_of(space: Id, page: Id) -> Result<Option<i32>> {
    let place = all(space)?.iter().position(|one| *one == page);
    Ok(place.map(i32::try_from).transpose()?)
}

pub fn bring_in(access: &Access, page: &WikiPage, place: Option<i32>) -> Result<()> {
    let Some(place) = place else {
        return Ok(());
    };
    let is_admin = access.require_open_space(page.space, Role::Admin).is_ok();
    if !is_admin || all(page.space)?.len() >= MOST {
        return Ok(());
    }
    statement(
        "INSERT INTO shortcut (space, page, position) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
    )
    .bind(page.space)
    .bind(page.id)
    .bind(BEHIND + place.clamp(0, BEHIND))
    .execute()?;
    Ok(())
}
