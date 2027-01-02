use acloud::db::statement;
use acloud::prelude::*;

use crate::history::noting;
use crate::order::ORDER;
use crate::parts;
use crate::source::fresh;

#[data]
pub struct Away {
    pub ids: Vec<i64>,
    pub on: bool,
}

pub fn set_away(ids: &[i64], is_on: bool) -> Result<()> {
    let person = me()?.id;
    noting(&person, ids, || {
        statement(
            r#"UPDATE "document" SET "away" = CASE WHEN $3 THEN coalesce("away", $4) END,
                   "place" = CASE WHEN $3 THEN -abs("place") ELSE abs("place") END,
                   "is_stale" = true
               WHERE "person" = $1
                 AND "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
        )
        .bind(person.clone())
        .bind(Json(ids.to_vec()))
        .bind(is_on)
        .bind(Timestamp::now())
        .execute()
    })?;
    parts::tell(ORDER, "")
}

pub fn count_away(person: &str) -> Result<i64> {
    let away = statement(
        r#"SELECT count(*) FROM "document" d JOIN "place" p ON p."id" = -d."place"
           WHERE d."person" = $1 AND p."person" = $1 AND d."away" IS NOT NULL
             AND (NOT p."mixed" OR p."checked" > $2)"#,
    )
    .bind(person.to_owned())
    .bind(fresh())
    .one::<(i64,)>()?;
    Ok(away.map_or(0, |(count,)| count))
}
