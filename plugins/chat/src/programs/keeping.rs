use acloud::prelude::*;
use acloud::serde_json::Value;

const KEPT_MARKS: i64 = 10;
const LARGEST: usize = 65_536;
const UNUSED_SECONDS: i64 = 86_400;

pub struct Kept {
    pub room: String,
    pub kind: String,
    pub value: Value,
}

fn next(person: &str, column: &'static str) -> Result<i64> {
    let statement = match column {
        "note" => {
            r#"INSERT INTO "reader" ("person", "revision", "note") VALUES ($1, 0, 1)
                ON CONFLICT ("person") DO UPDATE SET "note" = "reader"."note" + 1 RETURNING "note""#
        }
        _ => {
            r#"INSERT INTO "reader" ("person", "revision", "note") VALUES ($1, 1, 0)
                ON CONFLICT ("person") DO UPDATE SET "revision" = "reader"."revision" + 1
                RETURNING "revision""#
        }
    };
    let number: Option<(i64,)> = acloud::db::statement(statement)
        .bind(person.to_owned())
        .one()?;
    number.map(|(number,)| number).ok_or_else(Error::not_found)
}

pub fn keep(person: &str, room: &str, kind: &str, value: &Value) -> Result<()> {
    if value.to_string().len() > LARGEST || kind.len() > 200 {
        return Err(Error::invalid("problem.tooLarge"));
    }
    let revision = next(person, "revision")?;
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
    let number = next(person, "note")?;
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

pub fn bring(person: &str, blob: &str) -> Result<()> {
    acloud::blobs::keep(blob)?;
    acloud::db::statement(
        r#"INSERT INTO "brought" ("blob", "person", "at") VALUES ($1, $2, $3)
            ON CONFLICT ("blob") DO NOTHING"#,
    )
    .bind(blob.to_owned())
    .bind(person.to_owned())
    .bind(Timestamp::now())
    .execute()
    .map(drop)
}

pub fn used(blob: &str) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "brought" WHERE "blob" = $1"#)
        .bind(blob.to_owned())
        .execute()
        .map(drop)
}

fn give_back(left: Vec<(String,)>) -> Result<()> {
    left.into_iter()
        .try_for_each(|(blob,)| acloud::blobs::release(&blob))
}

pub fn tidy() -> Result<()> {
    let limit = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() - UNUSED_SECONDS);
    let left: Vec<(String,)> =
        acloud::db::statement(r#"DELETE FROM "brought" WHERE "at" < $1 RETURNING "blob""#)
            .bind(limit)
            .rows()?;
    give_back(left)
}

pub fn has_brought(person: &str, blob: &str) -> Result<bool> {
    let found: Option<(bool,)> = acloud::db::statement(
        r#"SELECT EXISTS (SELECT 1 FROM "brought" WHERE "blob" = $1 AND "person" = $2)"#,
    )
    .bind(blob.to_owned())
    .bind(person.to_owned())
    .one()?;
    Ok(found.is_some_and(|(is_own,)| is_own))
}

pub fn forget(person: &str) -> Result<()> {
    let left: Vec<(String,)> =
        acloud::db::statement(r#"DELETE FROM "brought" WHERE "person" = $1 RETURNING "blob""#)
            .bind(person.to_owned())
            .rows()?;
    give_back(left)?;
    for forgotten in [
        r#"DELETE FROM "reader" WHERE "person" = $1"#,
        r#"DELETE FROM "keepsake" WHERE "person" = $1"#,
        r#"DELETE FROM "waypoint" WHERE "person" = $1"#,
    ] {
        acloud::db::statement(forgotten)
            .bind(person.to_owned())
            .execute()?;
    }
    Ok(())
}
