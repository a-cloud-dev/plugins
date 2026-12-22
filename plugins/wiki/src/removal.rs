use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::access::{Access, Role};
use crate::language::refuse;
use crate::tables::{Restriction, Space};
use crate::{attachments, guards, index};

pub const KEPT_DAYS: u64 = 30;
const MOST_AT_ONCE: usize = 300;

#[data]
pub struct Removed {
    pub id: Id,
    pub title: String,
    pub emoji: String,
    pub state: String,
    pub state_at: Timestamp,
    pub below: i64,
}

pub fn set_state(access: &Access, id: Id, target: &str) -> Result<()> {
    let page = access.page(id, Role::Edit)?.page;
    match (target, page.state.as_str()) {
        ("current", "current") => Ok(()),
        ("current", _) => restore(id),
        ("archived" | "trashed", "current") => {
            let space = Space::get(page.space)?;
            if space.home_page == Some(id.get()) {
                return Err(refuse(
                    "The home page of a space cannot be removed",
                    "Die Startseite eines Bereichs kann nicht entfernt werden",
                ));
            }
            remove(id, target)
        }
        ("trashed", "archived") => {
            restore(id)?;
            remove(id, target)
        }
        _ => Err(refuse(
            "The page is already in the trash",
            "Die Seite ist schon im Papierkorb",
        )),
    }?;
    index::refresh(&guards::subtree(id)?)?;
    acloud::live::changed(Subject::new("space", page.space))
}

fn remove(id: Id, target: &str) -> Result<()> {
    statement(
        "WITH RECURSIVE sub AS (
             SELECT id FROM wiki_page WHERE id = $1
             UNION ALL SELECT p.id FROM wiki_page p JOIN sub ON p.parent = sub.id)
         UPDATE wiki_page SET state = $2, state_at = $3
         WHERE id IN (SELECT id FROM sub) AND state = 'current'",
    )
    .bind(id)
    .bind(target.to_owned())
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}

fn restore(id: Id) -> Result<()> {
    statement(
        "WITH RECURSIVE sub AS (
             SELECT id, state, state_at FROM wiki_page WHERE id = $1
             UNION ALL SELECT p.id, p.state, p.state_at FROM wiki_page p JOIN sub ON p.parent = sub.id
             WHERE p.state = sub.state AND p.state_at IS NOT DISTINCT FROM sub.state_at)
         UPDATE wiki_page SET state = 'current', state_at = NULL WHERE id IN (SELECT id FROM sub)",
    )
    .bind(id)
    .execute()?;
    let moved = statement(
        "UPDATE wiki_page SET parent = NULL
         WHERE id = $1 AND parent IN (SELECT id FROM wiki_page WHERE state <> 'current')",
    )
    .bind(id)
    .execute()?;
    if moved > 0 {
        guards::rebuild(id)?;
    }
    Ok(())
}

pub fn list(access: &Access, space: Id, state: &str) -> Result<Vec<Removed>> {
    access.require_space(space, Role::Edit)?;
    let rows: Vec<(Id, String, String, String, Timestamp, i64)> = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, p.state, p.state_at,
                    (SELECT count(*) FROM wiki_page c WHERE c.parent = p.id AND c.state_at = p.state_at)
             FROM wiki_page p
             WHERE p.space = $5 AND p.state = $6 AND ",
            crate::may_see!(),
            " AND NOT EXISTS (SELECT 1 FROM wiki_page q WHERE q.id = p.parent AND q.state = p.state AND q.state_at = p.state_at)
             ORDER BY p.state_at DESC, p.id LIMIT 500"
        ))
        .bind(space)
        .bind(state.to_owned())
        .rows()?;
    let shown = rows
        .into_iter()
        .map(|(id, title, emoji, state, state_at, below)| Removed {
            id,
            title,
            emoji,
            state,
            state_at,
            below,
        });
    Ok(shown.collect())
}

pub fn purge(access: &Access, id: Id) -> Result<Id> {
    let page = access.page(id, Role::Edit)?.page;
    if page.state != "trashed" {
        return Err(refuse(
            "Only pages in the trash can be deleted for good",
            "Nur Seiten im Papierkorb können endgültig gelöscht werden",
        ));
    }
    let all = guards::subtree(id)?;
    if all.len() > MOST_AT_ONCE {
        return Err(refuse(
            "Delete the pages below this one first",
            "Lösche zuerst die Seiten unter dieser Seite",
        ));
    }
    erase(&all)?;
    Ok(page.space)
}

pub fn erase(pages: &[Id]) -> Result<()> {
    if pages.is_empty() {
        return Ok(());
    }
    attachments::release_of(pages)?;
    index::forget(pages)?;
    let restrictions: Vec<(Id,)> = statement(
        "SELECT id FROM restriction WHERE page IN (SELECT value::bigint FROM jsonb_array_elements_text($1))",
    )
    .bind(Json(json!(pages)))
    .rows()?;
    statement(
        "DELETE FROM wiki_page WHERE id IN (SELECT value::bigint FROM jsonb_array_elements_text($1))",
    )
    .bind(Json(json!(pages)))
    .execute()?;
    for (id,) in restrictions {
        let item = Restriction::item(id);
        if item.can("delete")? && item.can("share")? {
            item.unregister()?;
        }
    }
    Ok(())
}

pub fn expired() -> Result<Vec<Id>> {
    let cutoff = Timestamp::now().minus(Duration::from_secs(KEPT_DAYS * 86_400));
    let rows: Vec<(Id,)> = statement(
        "SELECT p.id FROM wiki_page p WHERE p.state = 'trashed' AND p.state_at < $1
         AND NOT EXISTS (SELECT 1 FROM wiki_page c WHERE c.parent = p.id)
         ORDER BY p.id LIMIT 300",
    )
    .bind(cutoff)
    .rows()?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}
