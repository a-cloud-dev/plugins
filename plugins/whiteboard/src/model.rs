use std::time::Duration;

use acloud::db::statement;
use acloud::files::Entry;
use acloud::prelude::*;

pub use office_pdf_shared::{forget, keep_place, person_gone, pin, place};

const MOST_PICTURES: i64 = 300;
const KEPT: Duration = Duration::from_secs(3 * 24 * 60 * 60);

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

pub fn pictures(file: &str) -> Result<Vec<Picture>> {
    statement(
        r#"SELECT "id", "file", "key", "blob", "sent_at" FROM "picture"
           WHERE "file" = $1 ORDER BY "sent_at" DESC, "id" DESC LIMIT $2"#,
    )
    .bind(file.to_owned())
    .bind(MOST_PICTURES)
    .rows()
}

pub fn keep_picture(file: &str, key: &str, blob: &str) -> Result<bool> {
    let count = statement(
        r#"INSERT INTO "picture" ("file", "key", "blob", "sent_at") VALUES ($1, $2, $3, $4)
           ON CONFLICT ("file", "key") DO NOTHING"#,
    )
    .bind(file.to_owned())
    .bind(key.to_owned())
    .bind(blob.to_owned())
    .bind(Timestamp::now())
    .execute()?;
    Ok(count > 0)
}

pub fn drop_old_pictures() -> Result<()> {
    let old = statement(r#"DELETE FROM "picture" WHERE "sent_at" < $1 RETURNING "blob""#)
        .bind(Timestamp::now().minus(KEPT))
        .rows()?;
    release(old)
}

pub fn file_gone(file: &str) -> Result<()> {
    office_pdf_shared::file_gone(file)?;
    let gone = statement(r#"DELETE FROM "picture" WHERE "file" = $1 RETURNING "blob""#)
        .bind(file.to_owned())
        .rows()?;
    release(gone)
}

fn release(blobs: Vec<(String,)>) -> Result<()> {
    blobs
        .iter()
        .try_for_each(|(blob,)| acloud::blobs::release(blob))
}
