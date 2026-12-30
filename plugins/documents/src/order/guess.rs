use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use super::lessons::memory;
use super::nearest::{Guess, Paper};
use super::rules;
use crate::facts::Facts;
use crate::folded::folded;

const AT_ONCE: i64 = 100;

pub struct Guessed {
    pub id: i64,
    pub settled: String,
    pub sender: Option<i64>,
    pub ruled: Vec<i64>,
    pub guess: Guess,
}

type Row = (
    i64,
    String,
    Option<i64>,
    Option<Json<Vec<i64>>>,
    Option<Json<Facts>>,
    Option<Json<Vec<u32>>>,
);

pub fn guess() -> Result<bool> {
    let person = statement(
        r#"SELECT d."person" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           WHERE d."is_stale" AND w."state" = 'done' AND w."facts" IS NOT NULL LIMIT 1"#,
    )
    .one::<(String,)>()?;
    let Some((person,)) = person else {
        return Ok(false);
    };
    let rows: Vec<Row> = statement(
        r#"SELECT d."id", d."settled", d."sender", d."ruled", w."facts", w."traits"
           FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           WHERE d."person" = $1 AND d."is_stale" AND w."state" = 'done'
             AND w."facts" IS NOT NULL
           ORDER BY d."id" DESC LIMIT $2 FOR UPDATE OF d"#,
    )
    .bind(person.clone())
    .bind(AT_ONCE)
    .rows()?;
    let memory = memory(&person)?;
    let names = names(&person)?;
    let guessed = rows.into_iter().map(|row| {
        let (id, settled, sender, ruled, facts, traits) = row;
        let facts = facts.map(|facts| facts.0).unwrap_or_default();
        let paper = Paper {
            id,
            traits: traits.map(|traits| traits.0).unwrap_or_default(),
            sender: facts.sender.as_deref().map(folded),
            class: facts.kind,
        };
        let mut guess = memory.guess(&paper);
        let named = || {
            paper
                .sender
                .as_ref()
                .and_then(|name| names.get(name).copied())
        };
        guess.sender = guess.sender.or_else(named);
        Guessed {
            id,
            settled,
            sender,
            ruled: ruled.map(|ruled| ruled.0).unwrap_or_default(),
            guess,
        }
    });
    let mut guessed: Vec<Guessed> = guessed.collect();
    rules::apply(&person, &mut guessed)?;
    keep(&guessed)?;
    Ok(true)
}

fn names(person: &str) -> Result<BTreeMap<String, i64>> {
    let rows: Vec<(String, i64)> = statement(
        r#"SELECT "folded", "id" FROM "label" WHERE "person" = $1 AND "sort" = 'sender'"#,
    )
    .bind(person.to_owned())
    .rows()?;
    Ok(rows.into_iter().collect())
}

fn keep(guessed: &[Guessed]) -> Result<()> {
    type Kept = (i64, Option<i64>, Option<i64>, Vec<i64>, Vec<i64>);
    let rows: Vec<Kept> = guessed
        .iter()
        .map(|one| {
            let Guess { sender, kind, tags } = &one.guess;
            (one.id, *sender, *kind, tags.clone(), one.ruled.clone())
        })
        .collect();
    statement(
        r#"UPDATE "document" SET "guessed_sender" = (g.row->>1)::bigint,
               "guessed_kind" = (g.row->>2)::bigint, "guessed_tags" = g.row->3,
               "ruled" = g.row->4, "is_stale" = false
           FROM jsonb_array_elements($1) AS g(row) WHERE "document"."id" = (g.row->>0)::bigint"#,
    )
    .bind(Json(rows))
    .execute()
    .map(|_| ())
}
