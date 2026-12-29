use acloud::db::statement;
use acloud::files::{self, Entry};
use acloud::prelude::*;

use crate::source::{add, is_missing};

fn noted(person: &str) -> Result<Option<(String, String)>> {
    statement(r#"SELECT "folder", "name" FROM "desk" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .one()
}

pub fn desk(person: &str) -> Result<Option<String>> {
    Ok(open_desk(person)?.map(|entry| entry.name))
}

pub fn open_desk(person: &str) -> Result<Option<Entry>> {
    let Some((folder, _)) = noted(person)? else {
        return Ok(None);
    };
    match files::get(&folder) {
        Ok(entry) if entry.is_folder() && entry.writable => Ok(Some(entry)),
        Ok(_) => Ok(None),
        Err(error) if is_missing(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn choose(folder: &str) -> Result<String> {
    let person = me()?.id;
    let entry = files::get(folder)?;
    if !entry.is_folder() || !entry.writable {
        return Err(Error::invalid("choose a folder that may be changed"));
    }
    add(&entry.id)?;
    statement(
        r#"INSERT INTO "desk" ("person", "folder", "name") VALUES ($1, $2, $3)
           ON CONFLICT ("person") DO UPDATE SET "folder" = excluded."folder",
               "name" = excluded."name""#,
    )
    .bind(person)
    .bind(entry.id)
    .bind(entry.name.clone())
    .execute()
    .map(|_| entry.name)
}
