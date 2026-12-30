use acloud::db::statement;
use acloud::files::Entry;
use acloud::prelude::*;

pub use office_pdf_shared::{forget, keep_place, pin, place};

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
}

#[derive(Table)]
pub struct Place {
    pub id: Id,
    #[unique]
    #[person(goes)]
    pub person: String,
    pub folder: String,
}

#[derive(Table)]
#[table(unique(file, key))]
pub struct Picture {
    pub id: Id,
    pub file: String,
    pub key: String,
    pub blob: String,
    #[index]
    pub sent_at: Timestamp,
}

pub fn found(words: &str, pinned: bool, limit: i64) -> Result<Vec<Opened>> {
    let plain = words
        .trim()
        .to_lowercase()
        .replace('\\', r"\\")
        .replace('%', r"\%")
        .replace('_', r"\_");
    statement(
        r#"SELECT "id", "person", "file", "name", "seen", "pinned" FROM "opened"
           WHERE "person" = $1 AND lower("name") LIKE $2 AND ("pinned" OR NOT $4)
           ORDER BY "pinned" DESC, "seen" DESC, "id" DESC LIMIT $3"#,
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
           DO UPDATE SET "name" = excluded."name", "seen" = excluded."seen""#,
    )
    .bind(me()?.id)
    .bind(entry.id.clone())
    .bind(entry.name.clone())
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}
