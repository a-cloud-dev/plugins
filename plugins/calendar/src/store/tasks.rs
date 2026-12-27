use acloud::db;
use acloud::prelude::*;

use super::{Access, Sight, now};

const DONE_FOR_SECONDS: i64 = 30 * 86_400;
const MOST: i64 = 500;
const MOST_BYTES: i64 = 500_000;

pub struct HeldTask {
    pub calendar: String,
    pub uid: String,
    pub data: String,
}

pub fn tasks(all: &[Access]) -> Result<Vec<HeldTask>> {
    let ids: Vec<Id> = all.iter().map(|access| access.calendar.id).collect();
    let rows = db::statement(
        r#"SELECT "calendar", "uid", "class", "data" FROM (
             SELECT "calendar", "uid", "class", "data",
                    row_number() OVER "in_turn" AS "turn", sum("size") OVER "in_turn" AS "bytes"
             FROM "event"
             WHERE "calendar" IN (SELECT jsonb_array_elements_text($1)::bigint)
               AND "kind" = 'VTODO' AND "size" < 100000
               AND (strpos("data", 'STATUS:COMPLETED') = 0 OR "changed" > $2)
             WINDOW "in_turn" AS (
               ORDER BY strpos("data", 'STATUS:COMPLETED') > 0, "ends", "id")
           ) AS "held"
           WHERE "turn" <= $3 AND "bytes" <= $4 ORDER BY "turn""#,
    )
    .bind(Json(ids))
    .bind(now() - DONE_FOR_SECONDS)
    .bind(MOST)
    .bind(MOST_BYTES)
    .rows::<(Id, String, String, String)>()?;
    let is_seen = |calendar: Id, class: &str| {
        let mut held = all.iter();
        held.any(|access| access.calendar.id == calendar && access.role.sight(class) == Sight::Full)
    };
    let seen = rows
        .into_iter()
        .filter(|(calendar, _, class, ..)| is_seen(*calendar, class));
    Ok(seen
        .map(|(calendar, uid, _, data)| HeldTask {
            calendar: calendar.to_string(),
            uid,
            data,
        })
        .collect())
}
