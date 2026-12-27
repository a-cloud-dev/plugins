use acloud::db::statement;
use acloud::prelude::*;

use crate::access::Access;
use crate::language::refuse;

pub fn rebuild(page: Id) -> Result<()> {
    statement(
        "WITH RECURSIVE sub AS (
             SELECT id FROM wiki_page WHERE id = $1
             UNION ALL SELECT p.id FROM wiki_page p JOIN sub ON p.parent = sub.id)
         DELETE FROM guard WHERE page IN (SELECT id FROM sub)",
    )
    .bind(page)
    .execute()?;
    statement(
        "WITH RECURSIVE sub AS (
             SELECT id FROM wiki_page WHERE id = $1
             UNION ALL SELECT p.id FROM wiki_page p JOIN sub ON p.parent = sub.id),
         up AS (
             SELECT id AS page, id AS place FROM sub
             UNION ALL SELECT up.page, p.parent FROM up JOIN wiki_page p ON p.id = up.place WHERE p.parent IS NOT NULL)
         INSERT INTO guard (page, restriction, kind)
         SELECT up.page, r.id, r.kind FROM up JOIN restriction r ON r.page = up.place",
    )
    .bind(page)
    .execute()?;
    Ok(())
}

pub fn subtree(page: Id) -> Result<Vec<Id>> {
    let rows: Vec<(Id,)> = statement(
        "WITH RECURSIVE sub AS (
             SELECT id FROM wiki_page WHERE id = $1
             UNION ALL SELECT p.id FROM wiki_page p JOIN sub ON p.parent = sub.id)
         SELECT id FROM sub LIMIT 5000",
    )
    .bind(page)
    .rows()?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Drafts {
    Allowed,
    Refused,
}

pub fn require_branch(access: &Access, page: Id, drafts: Drafts) -> Result<()> {
    let found: Option<(bool,)> = access
        .ask(crate::visible_with!(
            "sub AS (
                 SELECT id FROM wiki_page WHERE id = $5
                 UNION ALL SELECT c.id FROM wiki_page c JOIN sub ON c.parent = sub.id)
             SELECT EXISTS (
                 SELECT 1 FROM wiki_page p JOIN sub ON sub.id = p.id
                 WHERE p.owner <> $1 AND p.space NOT IN (SELECT id FROM my_admin)
                   AND ((p.published IS NULL AND $6)
                        OR EXISTS (SELECT 1 FROM guard g WHERE g.page = p.id
                                   AND g.restriction NOT IN (SELECT id FROM my_key))))"
        ))
        .bind(page)
        .bind(drafts == Drafts::Refused)
        .one()?;
    if found == Some((false,)) {
        return Ok(());
    }
    Err(refuse(
        "There are pages below this one that you may not change",
        "Unter dieser Seite liegen Seiten, die du nicht ändern darfst",
    ))
}
