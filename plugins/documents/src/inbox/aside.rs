use acloud::db::statement;
use acloud::prelude::*;

use crate::history::{By, acting, noting};
use crate::order::ORDER;
use crate::parts;

#[data]
#[derive(Clone, Debug, Default)]
pub struct Before {
    pub settled: String,
    pub tags: Vec<i64>,
    #[serde(default)]
    pub taken: Vec<i64>,
}

pub fn set_aside(ids: Option<Vec<i64>>, is_on: bool) -> Result<i64> {
    let person = me()?.id;
    let changed = statement(
        r#"UPDATE "document" SET "aside" = $3 WHERE "person" = $1 AND "aside" <> $3
           AND length("settled") < 6
           AND ($2::jsonb IS NULL OR "id" IN
                (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e))"#,
    )
    .bind(person)
    .bind(ids.map(Json))
    .bind(is_on)
    .execute()?;
    Ok(i64::try_from(changed).unwrap_or(i64::MAX))
}

pub fn reopen(ids: &[i64]) -> Result<()> {
    let person = me()?.id;
    acting(By::Undo, || {
        noting(&person, ids, || open_again(&person, ids))
    })?;
    parts::tell(ORDER, "")
}

fn open_again(person: &str, ids: &[i64]) -> Result<()> {
    statement(
        r#"DELETE FROM "tagged" USING "document" d WHERE "tagged"."document" = d."id"
           AND d."person" = $1 AND d."before" IS NOT NULL
           AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)
           AND "tagged"."label" IN
               (SELECT e::bigint FROM jsonb_array_elements_text(d."before"->'tags') AS e)"#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .execute()?;
    statement(
        r#"INSERT INTO "tagged" ("document", "label")
           SELECT d."id", l."id" FROM "document" d JOIN "label" l ON l."person" = d."person"
           WHERE d."person" = $1 AND d."before"->'taken' @> to_jsonb(l."id")
             AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)
           ON CONFLICT ("document", "label") DO NOTHING"#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .execute()?;
    statement(
        r#"UPDATE "document" SET
               "sender" = CASE WHEN strpos("before"->>'settled', 's') > 0 THEN "sender" END,
               "kind" = CASE WHEN strpos("before"->>'settled', 'k') > 0 THEN "kind" END,
               "date" = CASE WHEN strpos("before"->>'settled', 'd') > 0 THEN "date" END,
               "amount" = CASE WHEN strpos("before"->>'settled', 'a') > 0 THEN "amount" END,
               "currency" = CASE WHEN strpos("before"->>'settled', 'a') > 0 THEN "currency" END,
               "number" = CASE WHEN strpos("before"->>'settled', 'n') > 0 THEN "number" END,
               "settled" = "before"->>'settled', "before" = NULL, "is_stale" = true, "taught" = $3
           WHERE "person" = $1 AND "before" IS NOT NULL
             AND "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .bind(Timestamp::now())
    .execute()
    .map(|_| ())
}
