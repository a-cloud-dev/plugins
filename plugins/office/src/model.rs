use acloud::db::statement;
use acloud::files::Entry;
use acloud::prelude::*;

use crate::Kind;

const MOST_WORDS: usize = 12;

pub use office_pdf_shared::{forget, keep_place, look_over, lose, only_there, pin, place};

#[derive(Table)]
#[table(unique(person, file))]
pub struct Opened {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    #[index]
    pub file: String,
    pub name: String,
    pub kind: String,
    pub seen: Timestamp,
    pub pinned: bool,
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
#[table(unique(person, kind))]
pub struct Options {
    pub id: Id,
    #[person(goes)]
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
           DO UPDATE SET "name" = excluded."name", "kind" = excluded."kind", "seen" = excluded."seen",
                         "lost" = NULL"#,
    )
    .bind(me()?.id)
    .bind(entry.id.clone())
    .bind(entry.name.clone())
    .bind(kind.key().to_owned())
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}

pub fn recent(kind: Option<&str>, words: &str, limit: u32) -> Result<Vec<Opened>> {
    let words = words.to_lowercase();
    let wanted: Vec<_> = words.split_whitespace().take(MOST_WORDS).collect();
    statement(
        r#"SELECT "id", "person", "file", "name", "kind", "seen", "pinned", "lost" FROM "opened"
           WHERE "person" = $1 AND ("kind" = $2 OR $2 = '')
             AND NOT EXISTS (
               SELECT 1 FROM jsonb_array_elements_text($3::jsonb) AS "word"
               WHERE strpos(lower("name"), "word") = 0)
           ORDER BY "lost" IS NOT NULL, "pinned" DESC, "seen" DESC, "id" DESC LIMIT $4"#,
    )
    .bind(me()?.id)
    .bind(kind.unwrap_or_default().to_owned())
    .bind(acloud::serde_json::json!(wanted).to_string())
    .bind(i64::from(limit))
    .rows()
}

pub fn person_gone(person: &str) -> Result<()> {
    office_pdf_shared::person_gone(person)?;
    statement(r#"DELETE FROM "options" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}

pub fn options(kind: &str) -> Result<String> {
    let found = Options::query()
        .filter(Options::PERSON.eq(me()?.id))
        .filter(Options::KIND.eq(kind))
        .all()?;
    Ok(found
        .into_iter()
        .next()
        .map(|options| options.content)
        .unwrap_or_default())
}

pub fn keep_options(kind: &str, content: &str) -> Result<()> {
    statement(
        r#"INSERT INTO "options" ("person", "kind", "content") VALUES ($1, $2, $3)
           ON CONFLICT ("person", "kind") DO UPDATE SET "content" = excluded."content""#,
    )
    .bind(me()?.id)
    .bind(kind.to_owned())
    .bind(content.to_owned())
    .execute()?;
    Ok(())
}
