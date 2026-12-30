use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;

use crate::{talk, work};

const LONGEST: i64 = 4 * 60 * 60;
const SHOWN_AFTER: i64 = 60 * 60;

#[derive(Table)]
pub struct Clock {
    pub id: Id,
    #[unique]
    pub file: String,
    pub ends_at: Option<Timestamp>,
    pub left_seconds: i64,
}

#[data]
pub struct Left {
    pub left: i64,
    pub runs: bool,
}

fn left(end: Option<Timestamp>, still: i64) -> i64 {
    let now = Timestamp::now().unix_micros();
    end.map_or(still, |end| {
        (end.unix_micros() - now + 999_999).div_euclid(1_000_000)
    })
}

pub fn shown(file: &str) -> Result<Option<Left>> {
    let found: Option<(Option<Timestamp>, i64)> =
        statement(r#"SELECT "ends_at", "left_seconds" FROM "clock" WHERE "file" = $1"#)
            .bind(file.to_owned())
            .one()?;
    let found = found.map(|(end, still)| (left(end, still), end.is_some()));
    let found = found.filter(|(left, _)| *left > -SHOWN_AFTER);
    Ok(found.map(|(left, runs)| Left {
        left: left.max(0),
        runs: runs && left > 0,
    }))
}

pub fn set(file: &str, left: i64, runs: bool) -> Result<()> {
    let entry = work::writable(file)?;
    if !(1..=LONGEST).contains(&left) {
        return Err(Error::invalid("a timer runs from a second to four hours"));
    }
    let time = Duration::from_secs(left.unsigned_abs());
    statement(
        r#"INSERT INTO "clock" ("file", "ends_at", "left_seconds") VALUES ($1, $2, $3)
           ON CONFLICT ("file") DO UPDATE SET "ends_at" = excluded."ends_at",
               "left_seconds" = excluded."left_seconds""#,
    )
    .bind(entry.id.clone())
    .bind(runs.then(|| Timestamp::now().plus(time)))
    .bind(left)
    .execute()?;
    acloud::live::changed(talk::subject(&entry.id))
}

pub fn drop_from(file: &str) -> Result<()> {
    let entry = work::writable(file)?;
    file_gone(&entry.id)?;
    acloud::live::changed(talk::subject(&entry.id))
}

pub fn file_gone(file: &str) -> Result<()> {
    statement(r#"DELETE FROM "clock" WHERE "file" = $1"#)
        .bind(file.to_owned())
        .execute()?;
    Ok(())
}
