use acloud::db::statement;
use acloud::files::{self, Entry};
use acloud::prelude::*;

use super::pattern::{Language, Pattern};
use crate::source::{add, is_missing};

#[data]
#[derive(Clone, Debug)]
pub struct SetUp {
    pub name: String,
    pub pattern: String,
}

pub struct Plan {
    pub folder: String,
    pub name: String,
    pub text: String,
    pub language: Language,
}

pub fn noted(person: &str) -> Result<Option<Plan>> {
    let noted = statement(
        r#"SELECT "folder", "name", "pattern", "language" FROM "filing" WHERE "person" = $1"#,
    )
    .bind(person.to_owned())
    .one::<(String, String, String, String)>()?;
    Ok(noted.map(|(folder, name, text, language)| Plan {
        folder,
        name,
        text,
        language: Language::coded(&language),
    }))
}

pub fn filing(person: &str) -> Result<Option<Plan>> {
    let Some(plan) = noted(person)? else {
        return Ok(None);
    };
    match files::get(&plan.folder) {
        Ok(entry) if entry.is_folder() && entry.writable => Ok(Some(Plan {
            name: entry.name,
            ..plan
        })),
        Ok(_) => Ok(None),
        Err(error) if is_missing(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

fn writable(folder: &str) -> Result<Entry> {
    let entry = files::get(folder)?;
    if entry.is_folder() && entry.writable {
        Ok(entry)
    } else {
        Err(Error::invalid("choose a folder that may be changed"))
    }
}

pub fn name_of(folder: &str) -> Result<String> {
    writable(folder).map(|entry| entry.name)
}

pub fn keep(folder: &str, text: &str, language: Language) -> Result<()> {
    let person = me()?.id;
    let text = text.trim();
    Pattern::read(text)?;
    let entry = writable(folder)?;
    add(&entry.id)?;
    statement(
        r#"INSERT INTO "filing" ("person", "folder", "name", "pattern", "language")
           VALUES ($1, $2, $3, $4, $5)
           ON CONFLICT ("person") DO UPDATE SET "folder" = excluded."folder",
               "name" = excluded."name", "pattern" = excluded."pattern",
               "language" = excluded."language""#,
    )
    .bind(person)
    .bind(entry.id)
    .bind(entry.name)
    .bind(text.to_owned())
    .bind(language.code().to_owned())
    .execute()
    .map(|_| ())
}

pub fn stop() -> Result<()> {
    statement(r#"DELETE FROM "filing" WHERE "person" = $1"#)
        .bind(me()?.id)
        .execute()
        .map(|_| ())
}
