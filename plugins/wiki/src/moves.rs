use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::access::Access;
use crate::language::refuse;
use crate::pages::{Place, require_place};
use crate::tables::WikiPage;
use crate::{guards, index, restrictions};

#[data]
pub struct MoveInput {
    pub space: Id,
    #[serde(default)]
    pub parent: Option<Id>,
    #[serde(default)]
    pub before: Option<Id>,
}

fn is_inside(candidate: Id, ancestor: Id) -> Result<bool> {
    let found: Option<(bool,)> = statement(
        "WITH RECURSIVE up AS (
             SELECT id, parent FROM wiki_page WHERE id = $1
             UNION ALL SELECT p.id, p.parent FROM wiki_page p JOIN up ON p.id = up.parent)
         SELECT EXISTS (SELECT 1 FROM up WHERE id = $2)",
    )
    .bind(candidate)
    .bind(ancestor)
    .one()?;
    Ok(found.is_some_and(|(inside,)| inside))
}

fn hold(page: &WikiPage, to: Id) -> Result<()> {
    let spaces = json!([page.space, to]);
    let _held: Vec<(Id,)> = statement(
        "SELECT id FROM space WHERE id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
         ORDER BY id FOR UPDATE",
    )
    .bind(Json(spaces))
    .rows()?;
    let now = WikiPage::get(page.id)?;
    if now.space == page.space && now.parent == page.parent {
        return Ok(());
    }
    Err(refuse(
        "Someone moved this page just now. Try again",
        "Jemand hat diese Seite gerade verschoben. Versuche es noch einmal",
    ))
}

fn change_space(page: &WikiPage, to: Id) -> Result<()> {
    if page.space == to {
        return Ok(());
    }
    statement(
        "WITH RECURSIVE sub AS (
             SELECT id FROM wiki_page WHERE id = $1
             UNION ALL SELECT p.id FROM wiki_page p JOIN sub ON p.parent = sub.id)
         UPDATE wiki_page SET space = $2 WHERE id IN (SELECT id FROM sub)",
    )
    .bind(page.id)
    .bind(to)
    .execute()?;
    statement(
        "UPDATE space SET home_page = NULL WHERE id = $1 AND home_page IN (
             SELECT id FROM wiki_page WHERE space = $2)",
    )
    .bind(page.space)
    .bind(to)
    .execute()?;
    crate::live::tree_changed(to)
}

fn renumber(page: Id, input: &MoveInput) -> Result<()> {
    let rows: Vec<(i64,)> = statement(
        "SELECT id FROM wiki_page WHERE space = $1 AND parent IS NOT DISTINCT FROM $2 AND id <> $3 AND NOT is_post
         ORDER BY position, id LIMIT 5000",
    )
    .bind(input.space)
    .bind(input.parent)
    .bind(page)
    .rows()?;
    let mut order: Vec<i64> = rows.into_iter().map(|(id,)| id).collect();
    let at = input
        .before
        .and_then(|before| order.iter().position(|id| *id == before.get()))
        .unwrap_or(order.len());
    order.insert(at, page.get());
    statement(
        "UPDATE wiki_page p SET position = v.place * 10
         FROM (SELECT value::bigint AS id, row_number() OVER () AS place FROM jsonb_array_elements_text($1)) v
         WHERE p.id = v.id AND p.position <> v.place * 10",
    )
    .bind(Json(json!(order)))
    .execute()?;
    Ok(())
}

pub fn move_page(access: &Access, id: Id, input: &MoveInput) -> Result<()> {
    let page = access.editable(id)?.page;
    let place = Place {
        space: input.space,
        parent: input.parent,
    };
    require_place(access, place)?;
    if page.is_post && input.parent.is_some() {
        return Err(refuse(
            "A post stays in the blog. Copy it to make a page of it",
            "Ein Beitrag bleibt im Blog. Kopiere ihn, um eine Seite daraus zu machen",
        ));
    }
    hold(&page, input.space)?;
    if let Some(parent) = input.parent
        && is_inside(parent, id)?
    {
        return Err(refuse(
            "A page cannot move into itself",
            "Eine Seite kann nicht in sich selbst verschoben werden",
        ));
    }
    let is_same_place = page.space == input.space && page.parent == input.parent;
    if page.space != input.space {
        guards::require_branch(access, id, guards::Drafts::Refused)?;
    }
    if !is_same_place {
        let before = restrictions::view_guards(id)?;
        statement("UPDATE wiki_page SET parent = $2 WHERE id = $1")
            .bind(id)
            .bind(input.parent)
            .execute()?;
        change_space(&page, input.space)?;
        guards::rebuild(id)?;
        restrictions::keep_after_move(access, id, &before)?;
        let below = guards::subtree(id)?;
        crate::rooms::align(&below)?;
        index::refresh(&below)?;
    }
    if !page.is_post {
        renumber(id, input)?;
    }
    crate::live::tree_changed(page.space)
}
