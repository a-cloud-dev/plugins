use acloud::db::statement;
use acloud::files::Entry;
use acloud::prelude::*;

use crate::Kind;

#[derive(Table)]
#[table(unique(person, file))]
pub struct Opened {
    pub id: Id,
    pub person: String,
    #[index]
    pub file: String,
    pub name: String,
    pub kind: String,
    pub seen: Timestamp,
    pub pinned: bool,
}

#[derive(Table)]
pub struct Place {
    pub id: Id,
    #[unique]
    pub person: String,
    pub folder: String,
}

#[derive(Table)]
#[table(unique(person, kind))]
pub struct Options {
    pub id: Id,
    pub person: String,
    pub kind: String,
    pub content: String,
}

pub fn remember(entry: &Entry) -> Result<()> {
    let Some(kind) = Kind::of(&entry.name) else {
        return Ok(());
    };
    statement(
        r#"INSERT INTO "opened" ("person", "file", "name", "kind", "seen", "pinned")
           VALUES ($1, $2, $3, $4, $5, false)
           ON CONFLICT ("person", "file")
           DO UPDATE SET "name" = excluded."name", "kind" = excluded."kind", "seen" = excluded."seen""#,
    )
    .bind(me()?.id)
    .bind(entry.id.clone())
    .bind(entry.name.clone())
    .bind(kind.key().to_owned())
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}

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
    statement(r#"DELETE FROM "options" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}

pub fn place() -> Result<Option<String>> {
    let found = Place::query().filter(Place::PERSON.eq(me()?.id)).all()?;
    Ok(found.into_iter().next().map(|place| place.folder))
}

pub fn keep_place(folder: &str) -> Result<()> {
    statement(
        r#"INSERT INTO "place" ("person", "folder") VALUES ($1, $2)
           ON CONFLICT ("person") DO UPDATE SET "folder" = excluded."folder""#,
    )
    .bind(me()?.id)
    .bind(folder.to_owned())
    .execute()?;
    Ok(())
}

pub fn options(kind: Kind) -> Result<String> {
    let found = Options::query()
        .filter(Options::PERSON.eq(me()?.id))
        .filter(Options::KIND.eq(kind.key()))
        .all()?;
    Ok(found
        .into_iter()
        .next()
        .map(|options| options.content)
        .unwrap_or_default())
}

pub fn keep_options(kind: Kind, content: &str) -> Result<()> {
    statement(
        r#"INSERT INTO "options" ("person", "kind", "content") VALUES ($1, $2, $3)
           ON CONFLICT ("person", "kind") DO UPDATE SET "content" = excluded."content""#,
    )
    .bind(me()?.id)
    .bind(kind.key().to_owned())
    .bind(content.to_owned())
    .execute()?;
    Ok(())
}
