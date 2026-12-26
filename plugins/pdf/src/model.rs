use acloud::db::statement;
use acloud::files::Entry;
use acloud::prelude::*;

#[derive(Table)]
#[table(unique(person, file), index(person, pinned, seen))]
pub struct Opened {
    pub id: Id,
    pub person: String,
    #[index]
    pub file: String,
    pub name: String,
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
pub struct Signature {
    pub id: Id,
    #[unique]
    pub person: String,
    pub drawing: String,
}

pub fn found(words: &str, limit: i64) -> Result<Vec<Opened>> {
    let plain = words
        .trim()
        .to_lowercase()
        .replace('\\', r"\\")
        .replace('%', r"\%")
        .replace('_', r"\_");
    statement(
        r#"SELECT "id", "person", "file", "name", "seen", "pinned" FROM "opened"
           WHERE "person" = $1 AND lower("name") LIKE $2
           ORDER BY "pinned" DESC, "seen" DESC, "id" DESC LIMIT $3"#,
    )
    .bind(me()?.id)
    .bind(format!("%{plain}%"))
    .bind(limit)
    .rows()
}

pub fn remember(entry: &Entry) -> Result<()> {
    statement(
        r#"INSERT INTO "opened" ("person", "file", "name", "seen", "pinned")
           VALUES ($1, $2, $3, $4, false)
           ON CONFLICT ("person", "file")
           DO UPDATE SET "name" = excluded."name", "seen" = excluded."seen""#,
    )
    .bind(me()?.id)
    .bind(entry.id.clone())
    .bind(entry.name.clone())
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
    statement(r#"DELETE FROM "signature" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}

pub fn signature() -> Result<Option<String>> {
    let found = Signature::query()
        .filter(Signature::PERSON.eq(me()?.id))
        .all()?;
    Ok(found.into_iter().next().map(|held| held.drawing))
}

pub fn keep_signature(drawing: Option<&str>) -> Result<()> {
    let person = me()?.id;
    let Some(drawing) = drawing else {
        statement(r#"DELETE FROM "signature" WHERE "person" = $1"#)
            .bind(person)
            .execute()?;
        return Ok(());
    };
    statement(
        r#"INSERT INTO "signature" ("person", "drawing") VALUES ($1, $2)
           ON CONFLICT ("person") DO UPDATE SET "drawing" = excluded."drawing""#,
    )
    .bind(person)
    .bind(drawing.to_owned())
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
