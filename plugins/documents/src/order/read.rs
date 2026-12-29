use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;

use super::traits;
use crate::facts::{self, Facts, Leaf};
use crate::queue::Sure;

const TOLD: i64 = 2;
const MOST_TRIES: i64 = 2;
const CLAIM: Duration = Duration::from_secs(60);

pub fn take() -> Result<Option<i64>> {
    let now = Timestamp::now();
    let taken = statement(
        r#"UPDATE "paper" SET "told" = least("told", 0) - 1, "due" = $2
           WHERE "id" = (SELECT "id" FROM "paper" WHERE "told" < $1 AND "state" = 'done'
                           AND ("told" >= 0 OR "due" < $3)
                         ORDER BY "told" DESC, "id" LIMIT 1 FOR UPDATE SKIP LOCKED)
           RETURNING "id", "told""#,
    )
    .bind(TOLD)
    .bind(now.plus(CLAIM))
    .bind(now)
    .one::<(i64, i64)>()?;
    let Some((paper, told)) = taken else {
        return Ok(None);
    };
    if told < -MOST_TRIES {
        keep(paper, &Facts::default(), Vec::new())?;
        return take();
    }
    Ok(Some(paper))
}

pub fn read(paper: i64) -> Result<()> {
    let sheets: Vec<(String, Option<Json<Sure>>)> = statement(
        r#"SELECT s."text", s."sure" FROM "sheet" s JOIN "paper" w ON w."id" = s."paper"
           WHERE s."paper" = $1 AND (s."number" < 2 OR s."number" = w."pages" - 1)
           ORDER BY s."number" LIMIT 3"#,
    )
    .bind(paper)
    .rows()?;
    let leaves: Vec<Leaf<'_>> = sheets
        .iter()
        .map(|(text, sure)| Leaf {
            text,
            sure: sure.as_ref().map(|sure| sure.0.as_slice()),
        })
        .collect();
    let today = statement("SELECT to_char(now(), 'YYYY-MM-DD')").one::<(String,)>()?;
    let facts = facts::of(&leaves, &today.unwrap_or_default().0);
    keep(paper, &facts, traits::of(&leaves))
}

fn keep(paper: i64, facts: &Facts, traits: Vec<u32>) -> Result<()> {
    statement(
        r#"UPDATE "paper" SET "told" = $2, "day" = $3, "facts" = $4, "traits" = $5
           WHERE "id" = $1"#,
    )
    .bind(paper)
    .bind(TOLD)
    .bind(facts.date.clone())
    .bind(Json(facts.clone()))
    .bind(Json(traits))
    .execute()?;
    statement(r#"UPDATE "document" SET "is_stale" = true WHERE "paper" = $1"#)
        .bind(paper)
        .execute()
        .map(|_| ())
}

pub fn forget(paper: i64) -> Result<()> {
    statement(
        r#"UPDATE "paper" SET "told" = 0, "day" = NULL, "facts" = NULL, "traits" = NULL
           WHERE "id" = $1"#,
    )
    .bind(paper)
    .execute()
    .map(|_| ())
}
