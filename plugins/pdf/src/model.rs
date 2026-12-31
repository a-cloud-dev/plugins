use acloud::db::statement;
use acloud::files::Entry;
use acloud::prelude::*;

pub use office_pdf_shared::{forget, keep_place, look_over, lose, only_there, pin, place};

#[derive(Table)]
#[table(unique(person, file), index(person, pinned, seen))]
pub struct Opened {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    #[index]
    pub file: String,
    pub name: String,
    pub seen: Timestamp,
    pub pinned: bool,
    pub page: Option<i32>,
    pub lost: Option<Timestamp>,
}

#[derive(Table)]
pub struct Place {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
    pub folder: String,
    pub lost: Option<Timestamp>,
}

#[derive(Table)]
pub struct Signature {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
    pub drawing: String,
}

pub fn found(words: &str, pinned: bool, limit: i64) -> Result<Vec<Opened>> {
    let plain = words
        .trim()
        .to_lowercase()
        .replace('\\', r"\\")
        .replace('%', r"\%")
        .replace('_', r"\_");
    statement(
        r#"SELECT "id", "person", "file", "name", "seen", "pinned", "page", "lost"
           FROM "opened"
           WHERE "person" = $1 AND lower("name") LIKE $2 AND ("pinned" OR NOT $4)
           ORDER BY "lost" IS NOT NULL, "pinned" DESC, "seen" DESC, "id" DESC LIMIT $3"#,
    )
    .bind(me()?.id)
    .bind(format!("%{plain}%"))
    .bind(limit)
    .bind(pinned)
    .rows()
}

pub fn remember(entry: &Entry) -> Result<()> {
    statement(
        r#"INSERT INTO "opened" ("person", "file", "name", "seen", "pinned")
           VALUES ($1, $2, $3, $4, false)
           ON CONFLICT ("person", "file")
           DO UPDATE SET "name" = excluded."name", "seen" = excluded."seen",
                         "lost" = NULL"#,
    )
    .bind(me()?.id)
    .bind(entry.id.clone())
    .bind(entry.name.clone())
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}

pub fn page(file: &str) -> Result<i32> {
    let found = Opened::query()
        .filter(Opened::PERSON.eq(me()?.id))
        .filter(Opened::FILE.eq(file.to_owned()))
        .all()?;
    Ok(found
        .into_iter()
        .find_map(|opened| opened.page)
        .unwrap_or_default())
}

pub fn keep_page(file: &str, page: i32) -> Result<()> {
    statement(r#"UPDATE "opened" SET "page" = $3 WHERE "person" = $1 AND "file" = $2"#)
        .bind(me()?.id)
        .bind(file.to_owned())
        .bind(page)
        .execute()?;
    Ok(())
}

pub fn person_gone(person: &str) -> Result<()> {
    office_pdf_shared::person_gone(person)?;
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
