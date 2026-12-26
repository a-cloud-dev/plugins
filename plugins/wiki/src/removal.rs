use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::access::{Access, Role};
use crate::guards::{Drafts, require_branch};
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
    access.require_open_space(page.space, Role::Edit)?;
    match (target, page.state.as_str()) {
        ("current", "current") | ("archived", "archived") => Ok(()),
        ("current", _) => restore(id),
        ("archived" | "trashed", "current") => {
            let space = Space::get(page.space)?;
            if space.home_page == Some(id.get()) {
                return Err(refuse(
                    "The home page of a space cannot be removed",
                    "Die Startseite eines Bereichs kann nicht entfernt werden",
                ));
            }
            require_branch(access, id, Drafts::Allowed)?;
            change(id, target)
        }
        ("trashed", "archived") => {
            require_branch(access, id, Drafts::Allowed)?;
            change(id, target)
        }
        _ => Err(refuse(
            "The page is already in the trash",
            "Die Seite ist schon im Papierkorb",
        )),
    }?;
    index::refresh(&guards::subtree(id)?)?;
    crate::live::text_changed(id)?;
    crate::live::tree_changed(page.space)
}

fn change(id: Id, target: &str) -> Result<()> {
    let since = (target != "current").then(Timestamp::now);
    statement(
        "WITH RECURSIVE sub AS (
             SELECT id, state, state_at FROM wiki_page WHERE id = $1
             UNION ALL SELECT p.id, p.state, p.state_at FROM wiki_page p JOIN sub ON p.parent = sub.id
             WHERE sub.state = 'current' OR (p.state = sub.state AND p.state_at = sub.state_at)),
         top AS (SELECT state, state_at FROM wiki_page WHERE id = $1)
         UPDATE wiki_page SET state = $2, state_at = $3
         WHERE id IN (SELECT sub.id FROM sub JOIN top ON top.state = sub.state
                      AND top.state_at IS NOT DISTINCT FROM sub.state_at)",
    )
    .bind(id)
    .bind(target.to_owned())
    .bind(since)
    .execute()?;
    Ok(())
}

fn restore(id: Id) -> Result<()> {
    let above: Option<(bool, bool)> = statement(
        "SELECT q.state <> 'current',
                EXISTS (SELECT 1 FROM guard g JOIN restriction r ON r.id = g.restriction
                        WHERE g.page = p.id AND r.page <> p.id)
         FROM wiki_page p JOIN wiki_page q ON q.id = p.parent WHERE p.id = $1",
    )
    .bind(id)
    .one()?;
    if above == Some((true, true)) {
        return Err(refuse(
            "The restriction of this page comes from the page above. Restore that one first",
            "Die Einschränkung dieser Seite kommt von der Seite darüber. Stelle zuerst diese wieder her",
        ));
    }
    change(id, "current")?;
    if above == Some((true, false)) {
        statement("UPDATE wiki_page SET parent = NULL WHERE id = $1")
            .bind(id)
            .execute()?;
    }
    Ok(())
}

pub fn list(access: &Access, space: Id, state: &str) -> Result<Vec<Removed>> {
    access.require_space(space, Role::Edit)?;
    let rows: Vec<(Id, String, String, String, Timestamp, i64)> = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, p.state, p.state_at,
                    (SELECT count(*) FROM wiki_page c WHERE c.parent = p.id AND c.state_at = p.state_at AND ",
            crate::sees!("c"),
            ")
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
    access.require_open_space(page.space, Role::Edit)?;
    require_branch(access, id, Drafts::Refused)?;
    let kept: Option<(bool,)> = statement(
        "WITH RECURSIVE sub AS (
             SELECT id, state FROM wiki_page WHERE id = $1
             UNION ALL SELECT p.id, p.state FROM wiki_page p JOIN sub ON p.parent = sub.id)
         SELECT EXISTS (SELECT 1 FROM sub WHERE state <> 'trashed')",
    )
    .bind(id)
    .one()?;
    if kept == Some((true,)) {
        return Err(refuse(
            "Archived pages lie below this one. Restore them or move them to the trash first",
            "Darunter liegen archivierte Seiten. Stelle sie zuerst wieder her oder lege sie in den Papierkorb",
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
    let restrictions: Vec<(Id,)> = statement(
        "SELECT id FROM restriction WHERE page = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))",
    )
    .bind(Json(json!(pages)))
    .rows()?;
    let rooms: Vec<(Id,)> = statement(
        "SELECT id FROM room WHERE page = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))",
    )
    .bind(Json(json!(pages)))
    .rows()?;
    statement(
        "DELETE FROM wiki_page WHERE id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))",
    )
    .bind(Json(json!(pages)))
    .execute()?;
    index::refresh(pages)?;
    if me()?.is_service {
        return Ok(());
    }
    for (id,) in rooms {
        crate::rooms::unregister(id)?;
    }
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
