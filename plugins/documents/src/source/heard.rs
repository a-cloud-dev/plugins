use acloud::db::statement;
use acloud::files::{self, Node};
use acloud::prelude::*;

use super::walk::is_missing;
use super::{PAPERS, drop_source, drop_unheld, is_read, keep_paper, look_again, never};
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
            Err(error) if is_missing(&error) => return removed(node),
            Err(error) => return Err(error),
        }
    }
    look_again()
}

pub fn removed(node: &Node) -> Result<()> {
    statement(r#"UPDATE "place" SET "checked" = $1 WHERE "mixed""#)
        .bind(never())
        .execute()?;
    let is_gone = match files::get(node.id()) {
        Ok(entry) => !entry.is_folder() && !is_read(&entry),
        Err(error) if is_missing(&error) => true,
        Err(error) => return Err(error),
    };
    match node {
        Node::File(file) if is_gone => {
            statement(r#"DELETE FROM "paper" WHERE "file" = $1"#)
                .bind(file.clone())
                .execute()?;
        }
        Node::Folder(folder) if is_gone => folder_gone(folder)?,
        _ => {}
    }
    look_again()
}

fn folder_gone(folder: &str) -> Result<()> {
    statement(
        r#"WITH RECURSIVE "inside" AS (
               SELECT "id", "person", "folder" FROM "place" WHERE "folder" = $1
               UNION
               SELECT p."id", p."person", p."folder" FROM "place" p
               JOIN "inside" i ON i."folder" = p."parent" AND i."person" = p."person")
           DELETE FROM "document" WHERE "place" IN (SELECT "id" FROM "inside")"#,
    )
    .bind(folder.to_owned())
    .execute()?;
    drop_unheld()
}

pub fn withdrawn(node: &Node) -> Result<()> {
    removed(node)?;
    let held = statement(r#"SELECT "id", "person" FROM "source" WHERE "folder" = $1"#)
        .bind(node.id().to_owned())
        .rows::<(i64, String)>()?;
    if held.is_empty() || files::get(node.id()).is_ok() {
        return Ok(());
    }
    for (source, person) in held {
        drop_source(source, &person)?;
    }
    Ok(())
}

pub fn person_gone(person: &str) -> Result<()> {
    for text in [
        r#"DELETE FROM "document" WHERE "person" = $1"#,
        r#"DELETE FROM "source" WHERE "person" = $1"#,
        r#"DELETE FROM "label" WHERE "person" = $1"#,
        r#"DELETE FROM "rule" WHERE "person" = $1"#,
        r#"DELETE FROM "listener" WHERE "person" = $1"#,
        r#"DELETE FROM "view" WHERE "person" = $1"#,
    ] {
        statement(text).bind(person.to_owned()).execute()?;
    }
    drop_unheld()
}
