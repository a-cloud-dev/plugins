use acloud::db::statement;
use acloud::files::{self, Node};
use acloud::prelude::*;

use super::gone::{PLACES_AT_ONCE, is_gone, is_missing, lose_file, lose_places};
use super::{PAPERS, drop_unheld, is_read, keep_paper, look_again, never};
use crate::parts;

pub fn changed(node: &Node) -> Result<()> {
    let Node::File(file) = node else {
        return look_again();
    };
    let holder = statement(
        r#"SELECT d."person" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           WHERE w."file" = $1 LIMIT 1"#,
    )
    .bind(file.clone())
    .one::<(String,)>()?;
    if let Some((person,)) = holder {
        match files::get(file) {
            Ok(entry) if is_read(&entry) => {
                keep_paper(&entry, &person)?;
                parts::tell(PAPERS, "")?;
            }
            Ok(_) => return removed(node),
            Err(error) if is_gone(&error) => return removed(node),
            Err(error) if is_missing(&error) => {}
            Err(error) => return Err(error),
        }
    }
    look_again()
}

pub fn removed(node: &Node) -> Result<()> {
    statement(r#"UPDATE "place" SET "checked" = $1, "asked" = NULL WHERE "mixed""#)
        .bind(never())
        .execute()?;
    let has_gone = match files::get(node.id()) {
        Ok(entry) => !entry.is_folder() && !is_read(&entry),
        Err(error) if is_missing(&error) => is_gone(&error),
        Err(error) => return Err(error),
    };
    match node {
        Node::File(file) if has_gone => lose_file(file)?,
        Node::Folder(folder) if has_gone => folder_gone(folder)?,
        _ => {}
    }
    look_again()
}

fn folder_gone(folder: &str) -> Result<()> {
    let mut after = 0;
    loop {
        let inside: Vec<(i64,)> = statement(
            r#"WITH RECURSIVE "inside" AS (
               SELECT "id", "person", "folder" FROM "place" WHERE "folder" = $1
               UNION
               SELECT p."id", p."person", p."folder" FROM "place" p
               JOIN "inside" i ON i."folder" = p."parent" AND i."person" = p."person")
           SELECT "id" FROM "inside" WHERE "id" > $2 ORDER BY "id" LIMIT $3"#,
        )
        .bind(folder.to_owned())
        .bind(after)
        .bind(PLACES_AT_ONCE)
        .rows()?;
        let Some((last,)) = inside.last() else {
            return Ok(());
        };
        after = *last;
        lose_places(&inside.into_iter().map(|(place,)| place).collect::<Vec<_>>())?;
    }
}

pub fn person_gone(person: &str) -> Result<()> {
    for text in [
        r#"DELETE FROM "document" WHERE "person" = $1"#,
        r#"DELETE FROM "source" WHERE "person" = $1"#,
        r#"DELETE FROM "label" WHERE "person" = $1"#,
        r#"DELETE FROM "rule" WHERE "person" = $1"#,
        r#"DELETE FROM "listener" WHERE "person" = $1"#,
        r#"DELETE FROM "view" WHERE "person" = $1"#,
        r#"DELETE FROM "past" WHERE "person" = $1"#,
        r#"DELETE FROM "desk" WHERE "person" = $1"#,
        r#"DELETE FROM "filing" WHERE "person" = $1"#,
        r#"DELETE FROM "marks" WHERE "person" = $1"#,
        r#"DELETE FROM "archive" WHERE "person" = $1"#,
        r#"DELETE FROM "slot" WHERE "person" = $1"#,
    ] {
        statement(text).bind(person.to_owned()).execute()?;
    }
    crate::export::drop_of(person)?;
    drop_unheld()
}
