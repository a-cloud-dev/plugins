use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;

use super::ALL;
use super::nearest::{Lesson, Memory, Paper};
use crate::facts::Class;

const QUIET: Duration = Duration::from_secs(4);
const PATIENCE: Duration = Duration::from_secs(60);
const MOST: i64 = 500;

type Row = (
    i64,
    String,
    Option<i64>,
    Option<i64>,
    Option<String>,
    Option<Json<Option<Class>>>,
    Json<Vec<u32>>,
    Json<Vec<i64>>,
);

pub fn spread() -> Result<bool> {
    let now = Timestamp::now();
    let person = statement(
        r#"SELECT "person" FROM "document" WHERE "taught" IS NOT NULL GROUP BY "person"
           HAVING max("taught") < $1 OR min("taught") < $2 ORDER BY min("taught") LIMIT 1"#,
    )
    .bind(now.minus(QUIET))
    .bind(now.minus(PATIENCE))
    .one::<(String,)>()?;
    let Some((person,)) = person else {
        return Ok(false);
    };
    statement(
        r#"UPDATE "document" SET "taught" = NULL, "is_stale" = "is_stale" OR length("settled") < $2
           WHERE "person" = $1 AND ("taught" IS NOT NULL OR length("settled") < $2)"#,
    )
    .bind(person)
    .bind(ALL.len() as i64)
    .execute()?;
    Ok(true)
}

pub fn is_waiting() -> Result<bool> {
    let waiting =
        statement(r#"SELECT EXISTS (SELECT 1 FROM "document" WHERE "taught" IS NOT NULL)"#)
            .one::<(bool,)>()?;
    Ok(waiting.is_some_and(|(is_waiting,)| is_waiting))
}

pub fn memory(person: &str) -> Result<Memory> {
    let rows: Vec<Row> = statement(
        r#"WITH "known" AS (
               SELECT d."id", d."settled", d."sender", d."kind", w."facts"->>'sender' AS "name",
                      w."facts"->'kind' AS "class", w."traits",
                      row_number() OVER (PARTITION BY d."sender" ORDER BY d."id" DESC) AS "one",
                      row_number() OVER (PARTITION BY d."kind" ORDER BY d."id" DESC) AS "other"
               FROM "document" d JOIN "place" p ON p."id" = d."place"
               JOIN "paper" w ON w."id" = d."paper"
               WHERE d."person" = $1 AND p."person" = $1 AND d."settled" <> ''
                 AND w."traits" IS NOT NULL)
           SELECT k."id", k."settled", k."sender", k."kind", k."name", k."class", k."traits",
                  coalesce((SELECT jsonb_agg(t."label") FROM "tagged" t
                            WHERE t."document" = k."id"), '[]'::jsonb)
           FROM "known" k WHERE k."one" <= 8 OR k."other" <= 20
           ORDER BY k."id" DESC LIMIT $2"#,
    )
    .bind(person.to_owned())
    .bind(MOST)
    .rows()?;
    Ok(Memory::of(rows.into_iter().map(lesson).collect()))
}

fn lesson((id, settled, sender, kind, name, class, traits, tags): Row) -> Lesson {
    Lesson {
        paper: Paper {
            id,
            traits: traits.0,
            sender: name.map(|name| crate::folded::folded(&name)),
            class: class.and_then(|class| class.0),
        },
        sender: settled.contains('s').then_some(sender),
        kind: settled.contains('k').then_some(kind),
        tags: (settled.contains('t') || !tags.0.is_empty()).then_some(tags.0),
    }
}
