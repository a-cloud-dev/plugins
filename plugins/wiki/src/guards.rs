use acloud::db::statement;
use acloud::prelude::*;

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
