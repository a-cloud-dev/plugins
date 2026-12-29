use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::matrix::house::{OneTime, Posted, Waiting};

pub const MOST_SPARE: i64 = 1000;
const MOST_WAITING: i64 = 100;
const MOST_CLAIMED: i64 = 20;
const MOST_POSTED: i64 = 200;
const DAY_SECONDS: i64 = 86_400;

const POST: &str = r#"INSERT INTO "posted" ("person", "device", "number", "sender", "kind", "value", "at")
    SELECT l."person", l."device", r."post", $2, $3, p.one->'content', $4
        FROM jsonb_array_elements($1::jsonb) AS p(one)
        JOIN "lock" l ON l."person" = p.one->>'person' AND p.one->>'device' IN (l."device", '*')
        JOIN "reader" r ON r."person" = l."person"
    ON CONFLICT DO NOTHING"#;
const TRIM: &str = r#"DELETE FROM "posted" WHERE "id" IN (SELECT o."id" FROM (SELECT "id",
        row_number() OVER (PARTITION BY "person", "device" ORDER BY "number" DESC) AS "place"
        FROM "posted" WHERE "sender" = $1 AND "person" = ANY(ARRAY(
            SELECT p.one->>'person' FROM jsonb_array_elements($2::jsonb) AS p(one)))) o
    WHERE o."place" > $3)"#;
const COUNT: &str = r#"INSERT INTO "claimed" ("person", "device", "claimer", "count", "at")
    VALUES ($1, $2, $3, 1, $4) ON CONFLICT ("person", "device", "claimer") DO UPDATE SET
        "count" = CASE WHEN "claimed"."at" < $5 THEN 1 ELSE "claimed"."count" + 1 END,
        "at" = CASE WHEN "claimed"."at" < $5 THEN excluded."at" ELSE "claimed"."at" END
    RETURNING "count""#;
const CLAIM: &str = r#"DELETE FROM "spare" WHERE "id" = (SELECT "id" FROM "spare"
    WHERE "person" = $1 AND "device" = $2 AND "algorithm" = $3 AND NOT "lasting"
    ORDER BY "id" LIMIT 1 FOR UPDATE SKIP LOCKED) RETURNING "name", "value""#;
const LASTING: &str = r#"UPDATE "spare" SET "used" = true WHERE "person" = $1 AND "device" = $2
    AND "algorithm" = $3 AND "lasting" RETURNING "name", "value""#;
const BRING: &str = r#"INSERT INTO "spare"
    ("person", "device", "algorithm", "name", "value", "lasting", "used")
    SELECT $1, $2, k.one->>'algorithm', k.one->>'id', k.one->'value', $4, false
        FROM jsonb_array_elements($3::jsonb) AS k(one) ON CONFLICT DO NOTHING"#;

fn is_within(claimer: &str, (person, device): (&str, &str)) -> Result<bool> {
    let now = Timestamp::now();
    let found: Option<(i64,)> = acloud::db::statement(COUNT)
        .bind(person.to_owned())
        .bind(device.to_owned())
        .bind(claimer.to_owned())
        .bind(now)
        .bind(Timestamp::from_unix_seconds(
            now.unix_seconds() - DAY_SECONDS,
        ))
        .one()?;
    Ok(found.is_some_and(|(count,)| count <= MOST_CLAIMED))
}

pub fn claim(claimer: &str, whose: (&str, &str), algorithm: &str) -> Result<Option<OneTime>> {
    let fresh = is_within(claimer, whose)?.then_some(CLAIM);
    for statement in fresh.into_iter().chain([LASTING]) {
        let found: Option<(String, Json<Value>)> = acloud::db::statement(statement)
            .bind(whose.0.to_owned())
            .bind(whose.1.to_owned())
            .bind(algorithm.to_owned())
            .one()?;
        if let Some((id, value)) = found {
            return Ok(Some(OneTime {
                algorithm: algorithm.to_owned(),
                id,
                value: value.0,
            }));
        }
    }
    Ok(None)
}

pub fn bring((person, device): (String, String), rows: Vec<Value>, spare: bool) -> Result<()> {
    acloud::db::statement(BRING)
        .bind(person)
        .bind(device)
        .bind(Json(rows))
        .bind(spare)
        .execute()
        .map(drop)
}

pub fn post(sender: &str, kind: &str, posted: &[&Posted]) -> Result<()> {
    let rows: Vec<Value> = posted
        .iter()
        .map(|one| json!({ "person": one.person, "device": one.device, "content": one.content }))
        .collect();
    acloud::db::statement(POST)
        .bind(Json(rows.clone()))
        .bind(sender.to_owned())
        .bind(kind.to_owned())
        .bind(Timestamp::now())
        .execute()?;
    acloud::db::statement(TRIM)
        .bind(sender.to_owned())
        .bind(Json(rows))
        .bind(MOST_POSTED)
        .execute()
        .map(drop)
}

pub fn waiting(person: String, device: String) -> Result<Vec<Waiting>> {
    let rows: Vec<(i64, String, String, Json<Value>)> = acloud::db::statement(
        r#"SELECT "number", "sender", "kind", "value" FROM "posted"
            WHERE "person" = $1 AND "device" = $2 ORDER BY "number" LIMIT $3"#,
    )
    .bind(person)
    .bind(device)
    .bind(MOST_WAITING)
    .rows()?;
    let told = rows
        .into_iter()
        .map(|(number, sender, kind, content)| Waiting {
            number,
            sender,
            kind,
            content: content.0,
        });
    Ok(told.collect())
}
