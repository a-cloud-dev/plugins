use acloud::db::statement;
use acloud::prelude::*;

use crate::ruling;

const NOWHERE: &str = "UTC";

pub fn is_given(person: &str) -> Result<bool> {
    if !ruling::has_faces()? {
        return Ok(false);
    }
    let given: Option<(i64,)> = statement(r#"SELECT 1::bigint FROM "consent" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .one()?;
    Ok(given.is_some())
}

pub fn give() -> Result<()> {
    if !ruling::has_faces()? {
        return Err(Error::not_found());
    }
    let me = me()?;
    statement(
        r#"INSERT INTO "consent" ("person", "since", "zone", "last")
           SELECT $1, $2, $3, coalesce((SELECT max("id") FROM "photo" WHERE "person" = $1), 0)
           WHERE extract(hour FROM $2 AT TIME ZONE $3) >= 0 ON CONFLICT DO NOTHING"#,
    )
    .bind(me.id)
    .bind(Timestamp::now())
    .bind(me.time_zone.unwrap_or_else(|| NOWHERE.to_owned()))
    .execute()?;
    Ok(())
}

pub fn take_back(person: &str) -> Result<()> {
    for table in [
        r#"DELETE FROM "consent" WHERE "person" = $1"#,
        r#"DELETE FROM "someone" WHERE "owner" = $1"#,
        r#"DELETE FROM "looked" WHERE "photo" IN (SELECT "id" FROM "photo" WHERE "person" = $1)"#,
    ] {
        statement(table).bind(person.to_owned()).execute()?;
    }
    Ok(())
}

pub fn take_back_all() -> Result<()> {
    for table in [
        r#"DELETE FROM "consent""#,
        r#"DELETE FROM "someone""#,
        r#"DELETE FROM "looked""#,
    ] {
        statement(table).execute()?;
    }
    Ok(())
}

pub fn require() -> Result<String> {
    let person = me()?.id;
    if holds(&person)? {
        Ok(person)
    } else {
        Err(Error::not_found())
    }
}

pub fn holds(person: &str) -> Result<bool> {
    if !ruling::has_faces()? {
        return Ok(false);
    }
    let held: Option<(i64,)> =
        statement(r#"SELECT 1::bigint FROM "consent" WHERE "person" = $1 FOR UPDATE"#)
            .bind(person.to_owned())
            .one()?;
    Ok(held.is_some())
}
