use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use super::field::{OwnField, Sort, one};
use crate::facts::typed;
use crate::folded::folded;
use crate::history::noting;
use crate::order::ORDER;
use crate::parts;
use crate::pieces::{MOST_LETTERS, by_many, until_empty};
use crate::shelf::is_day;

const LONGEST: usize = 500;
const MOST_WHOLE: usize = 12;
const PLACES: usize = 4;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub field: i64,
    pub text: String,
}

#[data]
pub struct Filled {
    pub ids: Vec<i64>,
    pub field: i64,
    pub text: String,
}

pub struct Kept {
    pub text: String,
    pub amount: Option<i64>,
}

pub fn decimal(text: &str) -> Option<i64> {
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text),
    };
    let (whole, part) = digits.split_once('.').unwrap_or((digits, "0"));
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|one| one.is_ascii_digit());
    let is_right = is_number(whole) && is_number(part);
    if !is_right || whole.len() > MOST_WHOLE || part.len() > PLACES {
        return None;
    }
    format!("{whole}{part:0<PLACES$}")
        .parse::<i64>()
        .ok()
        .map(|value| sign * value)
}

pub fn day(text: &str) -> Option<i64> {
    is_day(text)
        .then(|| text.replace('-', "").parse().ok())
        .flatten()
}

pub fn valid(field: &OwnField, text: &str) -> Result<Option<Kept>> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let kept = |amount: i64| Kept {
        text: text.to_owned(),
        amount: Some(amount),
    };
    let kept = match field.sort {
        Sort::Text => (text.chars().count() <= LONGEST).then(|| Kept {
            text: text.to_owned(),
            amount: None,
        }),
        Sort::Number => decimal(text).map(kept),
        Sort::Money => typed(text).map(|(cents, currency)| Kept {
            text: format!(
                "{}{}.{:02} {}",
                if cents < 0 { "-" } else { "" },
                cents.abs() / 100,
                cents.abs() % 100,
                currency.unwrap_or("EUR")
            ),
            amount: Some(cents),
        }),
        Sort::Day => day(text).map(kept),
        Sort::Truth => ["no", "yes"]
            .iter()
            .position(|one| *one == text)
            .map(|at| kept(i64::from(at == 1))),
        Sort::Choice => field
            .choices
            .iter()
            .find(|choice| choice.id.to_string() == text)
            .map(|choice| kept(choice.id)),
        Sort::Link => None,
    };
    kept.map(Some)
        .ok_or_else(|| Error::invalid("this does not fit the field"))
}

fn put(person: &str, ids: &[i64], field: i64, kept: Kept, is_over: bool) -> Result<u64> {
    statement(
        r#"INSERT INTO "value" ("document", "field", "text", "folded", "amount")
           SELECT d."id", f."id", $4, $5, $6 FROM "document" d
           JOIN "slot" f ON f."person" = d."person"
           WHERE d."person" = $1 AND f."id" = $3
             AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)
           ON CONFLICT ("document", "field") DO UPDATE SET "text" = excluded."text",
               "folded" = excluded."folded", "amount" = excluded."amount" WHERE $7"#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .bind(field)
    .bind(kept.text.clone())
    .bind(folded(&kept.text))
    .bind(kept.amount)
    .bind(is_over)
    .execute()
}

pub fn put_missing(person: &str, document: i64, field: i64, text: &str) -> Result<u64> {
    match valid(&one(person, field)?, text)? {
        Some(kept) => put(person, &[document], field, kept, false),
        None => Ok(0),
    }
}

pub fn set(ids: &[i64], field: i64, text: &str) -> Result<()> {
    let person = me()?.id;
    let kept = valid(&one(&person, field)?, text)?;
    noting(&person, ids, || fill(&person, ids, field, kept))?;
    parts::tell(ORDER, "")
}

fn fill(person: &str, ids: &[i64], field: i64, kept: Option<Kept>) -> Result<()> {
    match kept {
        Some(kept) => {
            put(person, ids, field, kept, true)?;
        }
        None => {
            statement(
                r#"DELETE FROM "value" WHERE "field" = $3 AND "document" IN (
                       SELECT d."id" FROM "document" d WHERE d."person" = $1
                         AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e))"#,
            )
            .bind(person.to_owned())
            .bind(Json(ids.to_vec()))
            .bind(field)
            .execute()?;
        }
    }
    statement(
        r#"DELETE FROM "followed" USING "rule" r WHERE r."id" = "followed"."rule"
           AND r."person" = $1 AND r."day_field" = $3
           AND "followed"."document" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .bind(field)
    .execute()?;
    statement(
        r#"UPDATE "document" SET "is_stale" = true WHERE "person" = $1
           AND "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .execute()
    .map(|_| ())
}

pub fn held(ids: &[i64]) -> Result<BTreeMap<i64, Vec<Held>>> {
    let some = |ids: Vec<i64>| {
        let after = |after: i64| {
            statement(
                r#"SELECT "id", "document", "field", "text" FROM (
                       SELECT "id", "document", "field", "text",
                              sum(octet_length("text") + 60) OVER (ORDER BY "id") AS "far"
                       FROM "value" WHERE "id" > $2
                         AND "document" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)) v
                   WHERE "far" <= $3 ORDER BY "id""#,
            )
            .bind(Json(ids.clone()))
            .bind(after)
            .bind(MOST_LETTERS)
            .rows::<(i64, i64, i64, String)>()
        };
        until_empty(0, after, |row| row.0)
    };
    let rows = by_many(ids, some)?;
    let mut held: BTreeMap<i64, Vec<Held>> = BTreeMap::new();
    for (_, document, field, text) in rows {
        held.entry(document).or_default().push(Held { field, text });
    }
    Ok(held)
}

#[cfg(test)]
mod tests {
    use super::decimal;

    #[test]
    fn numbers_are_kept_exactly_or_not_at_all() {
        let read = ["12", "-0.5", "3.1416", "999999999999.9999"].map(decimal);
        let refused = [
            "",
            "-",
            "1,5",
            "1.23456",
            ".5",
            "5.",
            "1e3",
            "1000000000000",
        ];

        let wanted = [120_000, -5_000, 31_416, 9_999_999_999_999_999];
        assert_eq!(read, wanted.map(Some));
        assert!(refused.iter().all(|text| decimal(text).is_none()));
    }
}
