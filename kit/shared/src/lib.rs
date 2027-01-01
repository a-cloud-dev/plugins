//! What Office and PDF keep the same way: the files a person opened, in the
//! table `opened`, and the folder new files go to, in the table `place`.
//! Each app declares both tables itself.

use acloud::db::statement;
use acloud::prelude::*;

mod lost;

pub use lost::{look_over, lose, only_there};

pub fn pin(file: &str, pinned: bool) -> Result<()> {
    statement(r#"UPDATE "opened" SET "pinned" = $3 WHERE "person" = $1 AND "file" = $2"#)
        .bind(me()?.id)
        .bind(file.to_owned())
        .bind(pinned)
        .execute()?;
    Ok(())
}

pub fn forget(file: &str) -> Result<()> {
    statement(r#"DELETE FROM "opened" WHERE "person" = $1 AND "file" = $2"#)
        .bind(me()?.id)
        .bind(file.to_owned())
        .execute()?;
    Ok(())
}

pub fn file_gone(file: &str) -> Result<()> {
    statement(r#"DELETE FROM "opened" WHERE "file" = $1"#)
        .bind(file.to_owned())
        .execute()?;
    statement(r#"DELETE FROM "place" WHERE "folder" = $1"#)
        .bind(file.to_owned())
        .execute()?;
    Ok(())
}

pub fn person_gone(person: &str) -> Result<()> {
    statement(r#"DELETE FROM "opened" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()?;
    statement(r#"DELETE FROM "place" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}

pub fn place() -> Result<Option<String>> {
    let found = statement(r#"SELECT "folder" FROM "place" WHERE "person" = $1"#)
        .bind(me()?.id)
        .one::<(String,)>()?;
    Ok(found.map(|(folder,)| folder))
}

pub fn keep_place(folder: &str) -> Result<()> {
    let person = me()?.id;
    statement(r#"DELETE FROM "place" WHERE "person" = $1"#)
        .bind(person.clone())
        .execute()?;
    statement(
        r#"INSERT INTO "place" ("person", "folder") VALUES ($1, $2)
           ON CONFLICT ("person") DO UPDATE SET "folder" = excluded."folder""#,
    )
    .bind(person)
    .bind(folder.to_owned())
    .execute()?;
    Ok(())
}
