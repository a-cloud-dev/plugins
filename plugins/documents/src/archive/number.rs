use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use super::label::{labels, number_in, raise};
use super::setup::{MOST, Numbers, archive};
use crate::history::noting;
use crate::shelf::paper_of;

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Given {
    Kept,
    Taken,
    Wrong,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Numbered {
    pub number: Option<i64>,
    pub label: Option<i64>,
}

#[data]
pub struct Numbering {
    pub text: Option<String>,
}

fn own() -> Result<(String, Numbers)> {
    let person = me()?.id;
    let archive = archive(&person)?.ok_or_else(Error::not_found)?;
    Ok((person, archive))
}

pub fn numbered(archive: &Numbers, ids: &[i64]) -> Result<BTreeMap<i64, Numbered>> {
    let rows: Vec<(i64, Option<i64>)> = statement(
        r#"SELECT "id", "archived" FROM "document"
           WHERE "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(ids.to_vec()))
    .rows()?;
    let labels = labels(ids, &archive.prefix)?;
    let one = |(id, number): (i64, Option<i64>)| {
        let label = labels.get(&id).map(|one| one.number);
        let label = label.filter(|label| number != Some(*label));
        (id, Numbered { number, label })
    };
    Ok(rows.into_iter().map(one).collect())
}

fn written(text: &str, prefix: &str) -> Option<i64> {
    let text = text.trim().to_uppercase();
    number_in(&text, prefix).or_else(|| number_in(&text, ""))
}

fn is_taken(person: &str, id: Option<i64>, number: i64) -> Result<bool> {
    let other = statement(r#"SELECT "id" FROM "document" WHERE "person" = $1 AND "archived" = $2"#)
        .bind(person.to_owned())
        .bind(number)
        .one::<(i64,)>()?;
    Ok(other.is_some_and(|(other,)| Some(other) != id))
}

fn put(person: &str, id: i64, number: Option<i64>) -> Result<()> {
    paper_of(id)?;
    noting(person, &[id], || put_now(person, id, number))
}

fn put_now(person: &str, id: i64, number: Option<i64>) -> Result<()> {
    let old: Option<(Option<i64>, i64)> = statement(
        r#"SELECT d."archived", a."last" FROM "document" d JOIN "archive" a ON a."person" = d."person"
           WHERE d."person" = $1 AND d."id" = $2"#,
    )
    .bind(person.to_owned())
    .bind(id)
    .one()?;
    statement(
        r#"UPDATE "document" SET "archived" = $3, "is_numbered" = true
           WHERE "person" = $1 AND "id" = $2"#,
    )
    .bind(person.to_owned())
    .bind(id)
    .bind(number)
    .execute()?;
    if old.is_some_and(|(old, last)| old == Some(last)) {
        statement(r#"UPDATE "archive" SET "last" = 0 WHERE "person" = $1"#)
            .bind(person.to_owned())
            .execute()?;
    }
    raise(person)
}

pub fn weigh(id: Option<i64>, text: &str) -> Result<Given> {
    let (person, archive) = own()?;
    if text.trim().is_empty() {
        return Ok(Given::Kept);
    }
    Ok(match written(text, &archive.prefix) {
        None => Given::Wrong,
        Some(number) if is_taken(&person, id, number)? => Given::Taken,
        Some(_) => Given::Kept,
    })
}

pub fn give(id: i64, text: &str) -> Result<Given> {
    let given = weigh(Some(id), text)?;
    if given == Given::Kept {
        let (person, archive) = own()?;
        put(&person, id, written(text, &archive.prefix))?;
    }
    Ok(given)
}

pub fn following(person: &str) -> Result<i64> {
    Ok(archive(person)?.map_or(1, |archive| archive.last + 1))
}

fn next(id: i64) -> Result<Given> {
    let (person, _) = own()?;
    statement(r#"SELECT "last" FROM "archive" WHERE "person" = $1 FOR UPDATE"#)
        .bind(person.clone())
        .one::<(i64,)>()?;
    let number = following(&person)?;
    if number > MOST {
        return Ok(Given::Taken);
    }
    put(&person, id, Some(number))?;
    Ok(Given::Kept)
}

pub fn give_as(id: i64, wanted: &Numbering) -> Result<Given> {
    match &wanted.text {
        Some(text) => give(id, text),
        None => next(id),
    }
}
