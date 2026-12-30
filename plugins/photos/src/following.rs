use acloud::db::statement;
use acloud::files::{self, Node};
use acloud::prelude::*;

use crate::fold::fold;
use crate::{WORK, indexing, kinds, parts, sources, walking};

pub fn changed(node: &Node) -> Result<()> {
    follow(node)?;
    parts::tell(WORK, "")
}

fn follow(node: &Node) -> Result<()> {
    let Node::File(file) = node else {
        return sources::walk_all_again();
    };
    let entry = match files::get(file) {
        Ok(entry) => entry,
        Err(error) if walking::is_gone(&error) => return gone(node),
        Err(error) => return Err(error),
    };
    if kinds::media_type(&entry).is_none() {
        return indexing::forget(file);
    }
    let known = statement(
        r#"UPDATE "photo" SET "name" = $2, "title" = $6, "size" = $3, "due" = $4,
                  "tries" = CASE WHEN "version" = $5 THEN "tries" ELSE 0 END,
                  "state" = CASE WHEN "version" = $5 THEN "state" ELSE 'new' END,
                  "version" = $5, "gone" = NULL
           WHERE "file" = $1"#,
    )
    .bind(file.clone())
    .bind(entry.name.clone())
    .bind(i64::try_from(entry.size).unwrap_or(i64::MAX))
    .bind(Timestamp::now())
    .bind(entry.version)
    .bind(fold(&entry.name))
    .execute()?;
    if known > 0 {
        look_again_around(file)
    } else {
        sources::walk_all_again()
    }
}

pub fn removed(node: &Node) -> Result<()> {
    gone(node)?;
    parts::tell(WORK, "")
}

fn gone(node: &Node) -> Result<()> {
    match node {
        Node::File(file) => {
            look_again_around(file)?;
            indexing::hide(file)
        }
        Node::Folder(folder) => sources::withdrawn(folder),
    }
}

fn look_again_around(file: &str) -> Result<()> {
    statement(
        r#"UPDATE "source" SET "again" = $1 WHERE "again" IS NULL AND "id" IN (
               SELECT "within"."source" FROM "within"
               JOIN "photo" ON "photo"."id" = "within"."photo" WHERE "photo"."file" = $2)"#,
    )
    .bind(Timestamp::now())
    .bind(file.to_owned())
    .execute()?;
    Ok(())
}
