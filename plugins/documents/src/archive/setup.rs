use acloud::db::statement;
use acloud::prelude::*;

use crate::order::ORDER;
use crate::parts;

const LETTERS: std::ops::RangeInclusive<usize> = 1..=10;
pub const MOST: i64 = 999_999_999;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Numbers {
    pub prefix: String,
    pub last: i64,
    pub printed: i64,
}

#[data]
pub struct Switch {
    pub on: bool,
    pub prefix: String,
    pub printed: Option<i64>,
}

pub fn archive(person: &str) -> Result<Option<Numbers>> {
    let held: Option<(String, i64, i64)> = statement(
        r#"SELECT "prefix", "last", "printed" FROM "archive" WHERE "person" = $1 AND "is_on""#,
    )
    .bind(person.to_owned())
    .one()?;
    Ok(held.map(|(prefix, last, printed)| Numbers {
        prefix,
        last,
        printed,
    }))
}

pub fn switch(wanted: &Switch) -> Result<()> {
    let prefix = wanted.prefix.trim().to_uppercase();
    let is_right =
        LETTERS.contains(&prefix.len()) && prefix.bytes().all(|one| one.is_ascii_alphabetic());
    if !is_right {
        return Err(Error::invalid("use one to ten letters"));
    }
    if wanted
        .printed
        .is_some_and(|last| !(1..=MOST).contains(&last))
    {
        return Err(Error::invalid("there is no such number"));
    }
    let person = me()?.id;
    statement(
        r#"INSERT INTO "archive" ("person", "prefix", "last", "printed", "is_on")
           VALUES ($1, $2, 0, coalesce($4, 0), $3) ON CONFLICT ("person") DO UPDATE SET
               "prefix" = excluded."prefix", "is_on" = excluded."is_on",
               "printed" = coalesce($4, "archive"."printed")"#,
    )
    .bind(person.clone())
    .bind(prefix)
    .bind(wanted.on)
    .bind(wanted.printed)
    .execute()?;
    statement(
        r#"UPDATE "document" SET "is_stale" = true WHERE "person" = $1 AND "archived" IS NULL
           AND EXISTS (SELECT 1 FROM "sheet" s WHERE s."paper" = "document"."paper"
                       AND s."codes" <> '')"#,
    )
    .bind(person)
    .execute()?;
    parts::tell(ORDER, "")
}
