use std::collections::BTreeSet;

use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::Value;

const KEPT_MARKS: i64 = 10;
const LARGEST: usize = 65_536;
const UNUSED_SECONDS: i64 = 86_400;
const POSTED_SECONDS: i64 = 30 * 86_400;
const PEOPLE_AT_ONCE: i64 = 1_000;

pub struct Kept {
    pub room: String,
    pub kind: String,
    pub value: Value,
}

#[derive(Clone, Copy)]
pub enum Counter {
    Revision,
    Note,
    Ring,
    Post,
}

const BUMPED: &str = r#"INSERT INTO "reader" ("person", "revision", "note", "ring", "post")
    SELECT p.person, ($2 = 0)::int, ($2 = 1)::int, ($2 = 2)::int, ($2 = 3)::int
        FROM jsonb_array_elements_text($1::jsonb) AS p(person) ORDER BY p.person
    ON CONFLICT ("person") DO UPDATE SET "revision" = "reader"."revision" + excluded."revision",
        "note" = "reader"."note" + excluded."note", "ring" = "reader"."ring" + excluded."ring",
        "post" = "reader"."post" + excluded."post""#;

pub fn bump(people: &[String], counter: Counter) -> Result<()> {
    let people: BTreeSet<String> = people.iter().cloned().collect();
    acloud::db::statement(BUMPED)
        .bind(Json(people))
        .bind(counter as i32)
        .execute()
        .map(drop)
}

fn next(person: &str, counter: Counter) -> Result<i64> {
    bump(&[person.to_owned()], counter)?;
    let found: Option<(i64, i64)> =
        acloud::db::statement(r#"SELECT "revision", "note" FROM "reader" WHERE "person" = $1"#)
            .bind(person.to_owned())
            .one()?;
    let (revision, note) = found.ok_or_else(Error::not_found)?;
    Ok(match counter {
        Counter::Note => note,
        _ => revision,
    })
}

pub fn rings(people: &[String]) -> Result<Vec<(String, i64)>> {
    acloud::db::statement(
        r#"SELECT p.person, coalesce(r."ring", 0) FROM jsonb_array_elements_text($1::jsonb) AS p(person)
            LEFT JOIN "reader" r ON r."person" = p.person"#,
    )
    .bind(Json(people.to_vec()))
    .rows()
}

pub fn keep(person: &str, room: &str, kind: &str, value: &Value) -> Result<()> {
    if value.to_string().len() > LARGEST || kind.len() > 200 {
        return Err(Error::invalid("problem.tooLarge"));
    }
    let revision = next(person, Counter::Revision)?;
    acloud::db::statement(
        r#"INSERT INTO "keepsake" ("person", "room", "kind", "value", "revision")
            VALUES ($1, $2, $3, $4, $5) ON CONFLICT ("person", "room", "kind")
            DO UPDATE SET "value" = excluded."value", "revision" = excluded."revision""#,
    )
    .bind(person.to_owned())
    .bind(room.to_owned())
    .bind(kind.to_owned())
    .bind(Json(value.clone()))
    .bind(revision)
    .execute()
    .map(drop)
}

pub fn kept(person: &str, room: &str, kind: &str) -> Result<Option<Value>> {
    let found: Option<(Json<Value>,)> = acloud::db::statement(
        r#"SELECT "value" FROM "keepsake" WHERE "person" = $1 AND "room" = $2 AND "kind" = $3"#,
    )
    .bind(person.to_owned())
    .bind(room.to_owned())
    .bind(kind.to_owned())
    .one()?;
    Ok(found.map(|(value,)| value.0))
}

pub fn since(person: &str, revision: i64) -> Result<(i64, Vec<Kept>)> {
    let rows: Vec<(String, String, Json<Value>, i64)> = acloud::db::statement(
        r#"SELECT "room", "kind", "value", "revision" FROM "keepsake"
            WHERE "person" = $1 AND "revision" > $2 ORDER BY "revision""#,
    )
    .bind(person.to_owned())
    .bind(revision)
    .rows()?;
    let last = rows.last().map_or(revision, |row| row.3);
    let found = rows.into_iter().map(|(room, kind, value, _)| Kept {
        room,
        kind,
        value: value.0,
    });
    Ok((last, found.collect()))
}

pub fn note(person: &str, device: &str, marks: &Value) -> Result<i64> {
    let number = next(person, Counter::Note)?;
    acloud::db::statement(
        r#"INSERT INTO "waypoint" ("person", "device", "number", "marks") VALUES ($1, $2, $3, $4)"#,
    )
    .bind(person.to_owned())
    .bind(device.to_owned())
    .bind(number)
    .bind(Json(marks.clone()))
    .execute()?;
    acloud::db::statement(
        r#"DELETE FROM "waypoint" WHERE "person" = $1 AND "device" = $2 AND "number" < (
            SELECT min("number") FROM (SELECT "number" FROM "waypoint" WHERE "person" = $1
                AND "device" = $2 ORDER BY "number" DESC LIMIT $3) newest)"#,
    )
    .bind(person.to_owned())
    .bind(device.to_owned())
    .bind(KEPT_MARKS)
    .execute()?;
    Ok(number)
}

pub fn recall(person: &str, device: &str, number: i64) -> Result<Option<Value>> {
    let found: Option<(Json<Value>,)> = acloud::db::statement(
        r#"SELECT "marks" FROM "waypoint" WHERE "person" = $1 AND "device" = $2 AND "number" = $3"#,
    )
    .bind(person.to_owned())
    .bind(device.to_owned())
    .bind(number)
    .one()?;
    Ok(found.map(|(marks,)| marks.0))
}

pub fn bring(person: &str, blob: &Blob) -> Result<()> {
    acloud::blobs::keep(&blob.id)?;
    acloud::db::statement(
        r#"INSERT INTO "brought" ("blob", "person", "at", "file") VALUES ($1, $2, $3, $4)
            ON CONFLICT ("blob") DO NOTHING"#,
    )
    .bind(blob.id.clone())
    .bind(person.to_owned())
    .bind(Timestamp::now())
    .bind(Json(blob.clone()))
    .execute()
    .map(drop)
}

pub fn used(blob: &str) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "brought" WHERE "blob" = $1"#)
        .bind(blob.to_owned())
        .execute()
        .map(drop)
}

pub fn tie(person: &str, event: &str) -> Result<()> {
    acloud::db::statement(
        r#"UPDATE "brought" SET "event" = $2 WHERE "person" = $1 AND "event" IS NULL"#,
    )
    .bind(person.to_owned())
    .bind(event.to_owned())
    .execute()
    .map(drop)
}

pub fn untie(event: &str) -> Result<()> {
    let left =
        acloud::db::statement(r#"DELETE FROM "brought" WHERE "event" = $1 RETURNING "blob""#)
            .bind(event.to_owned())
            .rows()?;
    give_back(left)
}

fn give_back(left: Vec<(String,)>) -> Result<()> {
    left.into_iter()
        .try_for_each(|(blob,)| acloud::blobs::release(&blob))
}

pub fn tidy() -> Result<()> {
    let limit = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() - UNUSED_SECONDS);
    let left: Vec<(String,)> = acloud::db::statement(
        r#"DELETE FROM "brought" WHERE "at" < $1 AND "event" IS NULL RETURNING "blob""#,
    )
    .bind(limit)
    .rows()?;
    give_back(left)?;
    let limit = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() - POSTED_SECONDS);
    acloud::db::statement(r#"DELETE FROM "claimed" WHERE "at" < $1"#)
        .bind(limit)
        .execute()?;
    tidy_posted(limit)
}

fn tidy_posted(limit: Timestamp) -> Result<()> {
    let people: Vec<(String,)> =
        acloud::db::statement(r#"SELECT DISTINCT "person" FROM "posted" WHERE "at" < $1 LIMIT $2"#)
            .bind(limit)
            .bind(PEOPLE_AT_ONCE)
            .rows()?;
    let mut people: Vec<String> = people.into_iter().map(|(person,)| person).collect();
    let away = crate::departed::away(&people)?;
    people.retain(|person| !away.contains(person));
    acloud::db::statement(
        r#"UPDATE "posted" SET "at" = $2
            WHERE "person" IN (SELECT jsonb_array_elements_text($1::jsonb))"#,
    )
    .bind(Json(away))
    .bind(Timestamp::now())
    .execute()?;
    acloud::db::statement(
        r#"DELETE FROM "posted" WHERE "at" < $2
            AND "person" IN (SELECT jsonb_array_elements_text($1::jsonb))"#,
    )
    .bind(Json(people))
    .bind(limit)
    .execute()
    .map(drop)
}

pub fn bearer(blob: &str) -> Result<Option<String>> {
    let found: Option<(String,)> =
        acloud::db::statement(r#"SELECT "person" FROM "brought" WHERE "blob" = $1"#)
            .bind(blob.to_owned())
            .one()?;
    Ok(found.map(|(person,)| person))
}

pub fn forget(person: &str) -> Result<()> {
    let left: Vec<(String,)> = acloud::db::statement(
        r#"DELETE FROM "brought" WHERE "person" = $1 AND "event" IS NULL RETURNING "blob""#,
    )
    .bind(person.to_owned())
    .rows()?;
    give_back(left)?;
    for forgotten in [
        r#"DELETE FROM "reader" WHERE "person" = $1"#,
        r#"DELETE FROM "keepsake" WHERE "person" = $1"#,
        r#"DELETE FROM "waypoint" WHERE "person" = $1"#,
        r#"DELETE FROM "lock" WHERE "person" = $1"#,
        r#"DELETE FROM "signet" WHERE "person" = $1"#,
        r#"DELETE FROM "signed" WHERE "person" = $1 OR "signer" = $1"#,
        r#"DELETE FROM "spare" WHERE "person" = $1"#,
        r#"DELETE FROM "posted" WHERE "person" = $1"#,
        r#"DELETE FROM "claimed" WHERE "person" = $1 OR "claimer" = $1"#,
        r#"DELETE FROM "vault" WHERE "person" = $1"#,
        r#"DELETE FROM "deposit" WHERE "person" = $1"#,
    ] {
        acloud::db::statement(forgotten)
            .bind(person.to_owned())
            .execute()?;
    }
    Ok(())
}

pub fn taken(person: &str, device: &str, number: i64) -> Result<()> {
    acloud::db::statement(
        r#"DELETE FROM "posted" WHERE "person" = $1 AND "device" = $2 AND "number" <= $3"#,
    )
    .bind(person.to_owned())
    .bind(device.to_owned())
    .bind(number)
    .execute()
    .map(drop)
}
