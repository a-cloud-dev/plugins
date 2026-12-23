use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::attachments::{self, COVER_PREFIX};
use crate::removal::KEPT_DAYS;
use crate::tables::Attachment;

#[data]
pub struct RemovedFile {
    pub id: Id,
    pub name: String,
    pub size: i64,
    pub page: Id,
    pub title: String,
    pub older: i64,
    pub deleted_at: Timestamp,
}

fn discarded(access: &Access, id: Id) -> Result<(Attachment, Timestamp)> {
    let found = Attachment::get(id)?;
    let page = access.editable(found.page)?.page;
    match found.deleted_at {
        Some(at) if page.state == "current" => Ok((found, at)),
        _ => Err(Error::not_found()),
    }
}

pub fn discard(access: &Access, id: Id) -> Result<()> {
    let found = Attachment::get(id)?;
    let page = access.editable(found.page)?.page.id;
    if found.deleted_at.is_some() {
        return Err(Error::not_found());
    }
    statement(
        "UPDATE attachment SET deleted_at = $3 WHERE page = $1 AND deleted_at IS NULL AND (id = $2 OR newest = $2)",
    )
    .bind(page)
    .bind(id)
    .bind(Timestamp::now())
    .execute()?;
    statement("UPDATE wiki_page SET cover = '' WHERE id = $1 AND cover = $2")
        .bind(page)
        .bind(format!("{COVER_PREFIX}{id}"))
        .execute()?;
    crate::live::text_changed(page)
}

pub fn restore(access: &Access, id: Id) -> Result<()> {
    let (found, at) = discarded(access, id)?;
    let held = attachments::of(found.page)?;
    attachments::require_room(held.len())?;
    let current = held
        .iter()
        .find(|one| one.newest.is_none() && one.name == found.name);
    let newest = current.map(|one| one.id);
    statement(
        "UPDATE attachment SET deleted_at = NULL, newest = CASE WHEN id = $2 THEN $4 ELSE coalesce($4, $2) END
         WHERE page = $1 AND deleted_at = $3 AND (id = $2 OR newest = $2)",
    )
    .bind(found.page)
    .bind(id)
    .bind(at)
    .bind(newest)
    .execute()?;
    crate::live::text_changed(found.page)
}

pub fn purge(access: &Access, id: Id) -> Result<()> {
    let (found, at) = discarded(access, id)?;
    let gone: Vec<(String,)> = statement(
        "DELETE FROM attachment WHERE page = $1 AND deleted_at = $3 AND (id = $2 OR newest = $2) RETURNING blob",
    )
    .bind(found.page)
    .bind(id)
    .bind(at)
    .rows()?;
    release(gone)
}

fn release(gone: Vec<(String,)>) -> Result<()> {
    attachments::release_if_unused(gone.into_iter().map(|(blob,)| blob).collect())
}

pub fn list(access: &Access, space: Id) -> Result<Vec<RemovedFile>> {
    access.require_space(space, Role::Edit)?;
    let rows: Vec<(Id, String, i64, Id, String, i64, Timestamp)> = access
        .ask(crate::visible!(
            "SELECT a.id, a.name, a.size, p.id, p.title,
                    (SELECT count(*) FROM attachment o
                     WHERE o.page = a.page AND o.newest = a.id AND o.deleted_at = a.deleted_at), a.deleted_at
             FROM attachment a JOIN wiki_page p ON p.id = a.page
             WHERE a.deleted_at IS NOT NULL AND p.space = $5 AND p.state = 'current' AND ",
            crate::may_see!(),
            " AND NOT EXISTS (SELECT 1 FROM attachment o WHERE o.id = a.newest AND o.deleted_at = a.deleted_at)
             ORDER BY a.deleted_at DESC, a.id LIMIT 500"
        ))
        .bind(space)
        .rows()?;
    let shown =
        rows.into_iter().map(
            |(id, name, size, page, title, older, deleted_at)| RemovedFile {
                id,
                name,
                size,
                page,
                title,
                older,
                deleted_at,
            },
        );
    Ok(shown.collect())
}

pub fn forget_old() -> Result<()> {
    loop {
        let gone: Vec<(String,)> = statement(
            "DELETE FROM attachment WHERE id IN (
                 SELECT id FROM attachment WHERE deleted_at < $1 ORDER BY id LIMIT 1000)
             RETURNING blob",
        )
        .bind(Timestamp::now().minus(Duration::from_secs(KEPT_DAYS * 86_400)))
        .rows()?;
        if gone.is_empty() {
            return Ok(());
        }
        release(gone)?;
        acloud::db::save()?;
    }
}
