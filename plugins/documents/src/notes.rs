use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::folded::folded;
use crate::history::{Happened, moments};
use crate::order::ORDER;
use crate::parts;
use crate::pieces::{MOST_LETTERS, by_many, until_empty};
use crate::shelf::{keep_past, open_ones, paper_of};

const LONGEST: usize = 5_000;
const MOST: i64 = 100;
const MOST_TOGETHER: i64 = 100_000;

#[data]
pub struct New {
    pub ids: Vec<i64>,
    pub text: String,
}

#[data]
pub struct Words {
    pub text: String,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remark {
    pub id: i64,
    pub made: Timestamp,
    pub text: String,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Known {
    pub added: Timestamp,
    pub notes: Vec<Remark>,
    pub moments: Vec<Happened>,
}

fn valid(text: &str) -> Result<String> {
    let text = text.trim();
    if text.chars().count() > LONGEST {
        return Err(Error::invalid("this note is too long"));
    }
    Ok(text.to_owned())
}

pub fn put(ids: &[i64], text: &str, past: Option<i64>) -> Result<Option<i64>> {
    let text = valid(text)?;
    if text.is_empty() {
        return Err(Error::invalid("a note needs words"));
    }
    if let [id] = ids {
        paper_of(*id)?;
    }
    let made: Vec<(i64,)> = statement(
        r#"INSERT INTO "note" ("document", "made", "text", "folded", "past")
           SELECT d."id", $3, $4, $5, $6 FROM "document" d WHERE d."person" = $1 AND d."place" > 0
             AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)
             AND (SELECT count(*) < $7 AND coalesce(sum(octet_length(n."text")), 0)
                         + octet_length($4) <= $8 FROM "note" n WHERE n."document" = d."id")
           RETURNING "id""#,
    )
    .bind(me()?.id)
    .bind(Json(ids.to_vec()))
    .bind(Timestamp::now())
    .bind(text.clone())
    .bind(folded(&text))
    .bind(past)
    .bind(MOST)
    .bind(MOST_TOGETHER)
    .rows()?;
    parts::tell(ORDER, "")?;
    match (made.as_slice(), ids) {
        ([], [_]) => Err(Error::invalid("there is no room for more notes here")),
        (made, _) => Ok(made.first().map(|(id,)| *id)),
    }
}

pub fn add(new: &New) -> Result<Option<i64>> {
    let ids = open_ones(&new.ids)?;
    let past = keep_past(&ids, false)?;
    put(&ids, &new.text, past)?;
    Ok(past)
}

pub fn change(id: i64, text: &str) -> Result<()> {
    let text = valid(text)?;
    let held = statement(
        r#"SELECT n."document" FROM "note" n JOIN "document" d ON d."id" = n."document"
           WHERE n."id" = $1 AND d."person" = $2"#,
    )
    .bind(id)
    .bind(me()?.id)
    .one::<(i64,)>()?;
    let (document,) = held.ok_or_else(Error::not_found)?;
    paper_of(document)?;
    if text.is_empty() {
        statement(r#"DELETE FROM "note" WHERE "id" = $1"#)
            .bind(id)
            .execute()?;
    } else {
        let changed = statement(
            r#"UPDATE "note" SET "text" = $2, "folded" = $3 WHERE "id" = $1
                 AND (SELECT coalesce(sum(octet_length(n."text")), 0) FROM "note" n
                      WHERE n."document" = $4 AND n."id" <> $1) + octet_length($2) <= $5"#,
        )
        .bind(id)
        .bind(text.clone())
        .bind(folded(&text))
        .bind(document)
        .bind(MOST_TOGETHER)
        .execute()?;
        if changed == 0 {
            return Err(Error::invalid("there is no room for more notes here"));
        }
    }
    parts::tell(ORDER, "")
}

pub fn counts(ids: &[i64]) -> Result<BTreeMap<i64, i64>> {
    let rows: Vec<(i64, i64)> = statement(
        r#"SELECT "document", count(*) FROM "note"
           WHERE "document" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)
           GROUP BY "document""#,
    )
    .bind(Json(ids.to_vec()))
    .rows()?;
    Ok(rows.into_iter().collect())
}

type Written = (i64, i64, Timestamp, String);

pub fn notes(ids: &[i64]) -> Result<Vec<(i64, Remark)>> {
    let some = |ids: Vec<i64>| {
        let after = |after: i64| {
            statement(
                r#"SELECT "document", "id", "made", "text" FROM (
                       SELECT "document", "id", "made", "text",
                              sum(octet_length("text") + 60) OVER (ORDER BY "id") AS "far"
                       FROM "note" WHERE "id" > $2
                         AND "document" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)) n
                   WHERE "far" <= $3 ORDER BY "id""#,
            )
            .bind(Json(ids.clone()))
            .bind(after)
            .bind(MOST_LETTERS)
            .rows::<Written>()
        };
        until_empty(0, after, |row| row.1)
    };
    let rows = by_many(ids, some)?;
    let notes = rows
        .into_iter()
        .map(|(document, id, made, text)| (document, Remark { id, made, text }));
    Ok(notes.collect())
}

pub fn known(document: i64) -> Result<Known> {
    paper_of(document)?;
    let added = statement(r#"SELECT "added" FROM "document" WHERE "id" = $1"#)
        .bind(document)
        .one::<(Timestamp,)>()?;
    let (added,) = added.ok_or_else(Error::not_found)?;
    let notes = notes(&[document])?;
    Ok(Known {
        added,
        notes: notes.into_iter().map(|(_, note)| note).collect(),
        moments: moments(document)?,
    })
}
