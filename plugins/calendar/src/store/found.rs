use acloud::db;
use acloud::prelude::*;

use super::events::{Head, raw_text};
use super::roles::Sight;
use super::tables::Event;
use super::{Access, facts, now};

pub(super) const READING: i32 = 1;
const READ_AT_ONCE: i64 = 500;
const BYTES_AT_ONCE: i64 = 600_000;

pub fn worded(access: &Access, terms: &[String], limit: u32) -> Result<Vec<Head>> {
    let ids = db::statement(
        r#"SELECT "id" FROM "event" WHERE "calendar" = $1 AND "kind" = 'VEVENT'
             AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($2) AS "term"
               WHERE strpos(CASE WHEN "words" = '' THEN lower("title") ELSE "words" END, "term") = 0)
           ORDER BY greatest("starts"::numeric - $3, $3 - "ends"::numeric, 0), "id" DESC LIMIT $4"#,
    )
    .bind(access.calendar.id)
    .bind(Json(terms.to_vec()))
    .bind(now())
    .bind(i64::from(limit))
    .rows::<(Id,)>()?;
    let mut heads = Event::query()
        .filter(Event::ID.is_in(ids.into_iter().map(|(id,)| id)))
        .only::<Head>()
        .all()?;
    heads.retain(|head| access.role.sight(&head.class) == Sight::Full);
    Ok(heads)
}

pub fn read_again() -> Result<()> {
    let old = db::statement(
        r#"SELECT "id", "size" FROM "event" WHERE "reading" < $1 ORDER BY "reading", "id" DESC LIMIT $2"#,
    )
    .bind(READING)
    .bind(READ_AT_ONCE)
    .rows::<(Id, i32)>()?;
    let mut bytes = 0;
    let fitting = old.into_iter().take_while(|(_, size)| {
        let is_first = bytes == 0;
        bytes += i64::from(*size).max(1);
        is_first || bytes <= BYTES_AT_ONCE
    });
    for (id, _) in fitting {
        let words = facts::read(&raw_text(id)?).map(|facts| facts.words);
        db::statement(r#"UPDATE "event" SET "words" = $2, "reading" = $3 WHERE "id" = $1"#)
            .bind(id)
            .bind(words.unwrap_or_default())
            .bind(READING)
            .execute()?;
    }
    Ok(())
}
