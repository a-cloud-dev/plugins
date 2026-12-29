use acloud::db::statement;
use acloud::prelude::*;

use super::words::Words;
use super::{Order, Show, Wanted};
use crate::source::fresh;

pub const SHOWN: i64 = 50;

pub struct Hit {
    pub id: i64,
    pub paper: i64,
    pub file: String,
    pub name: String,
    pub date: String,
    pub state: String,
    pub reason: Option<String>,
    pub pages: i64,
    pub sender: Option<i64>,
    pub kind: Option<i64>,
    pub copies: i64,
    pub total: i64,
}

type Found = (
    i64,
    i64,
    String,
    String,
    String,
    String,
    Option<String>,
    i64,
    Option<i64>,
    Option<i64>,
    i64,
    i64,
);

const FIND: &str = r#"WITH "mine" AS (
        SELECT d."id", d."paper", d."sender", d."kind", d."added", p."name" AS "place", p."source",
               coalesce(d."date", to_char(w."changed", 'YYYY-MM-DD')) AS "day",
               w."file", w."name", w."folded", w."state", w."reason", w."pages", w."print"
        FROM "document" d JOIN "place" p ON p."id" = d."place" JOIN "paper" w ON w."id" = d."paper"
        WHERE d."person" = $1 AND p."person" = $1 AND (NOT p."mixed" OR p."checked" > $2)),
    "alike" AS (SELECT "print", count(*) AS "many" FROM "mine"
        WHERE "print" IS NOT NULL GROUP BY "print" HAVING count(*) > 1)
    SELECT m."id", m."paper", m."file", m."name", m."day", m."state", m."reason", m."pages",
           m."sender", m."kind", coalesce(a."many", 1), count(*) OVER ()
    FROM "mine" m LEFT JOIN "alike" a ON a."print" = m."print"
    WHERE ($5::bigint IS NULL OR m."sender" = $5)
      AND ($6::bigint IS NULL OR m."kind" = $6)
      AND ($7::bigint IS NULL OR EXISTS (SELECT 1 FROM "tagged" t
               WHERE t."document" = m."id" AND t."label" = $7))
      AND ($8::text IS NULL OR m."day" >= $8) AND ($9::text IS NULL OR m."day" <= $9)
      AND ($10::bigint IS NULL OR EXISTS (SELECT 1 FROM "place" c WHERE c."id" = $10
               AND c."person" = $1 AND c."source" = m."source"
               AND (m."place" = c."name" OR starts_with(m."place", concat(c."name", ' / ')))))
      AND CASE $11 WHEN 'unread' THEN m."state" = 'failed' OR m."reason" IS NOT NULL
                   WHEN 'twice' THEN a."many" IS NOT NULL ELSE true END
      AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($3) AS w(word)
               WHERE strpos(m."folded", w.word) = 0 AND NOT EXISTS (SELECT 1 FROM "sheet" s
                     WHERE s."paper" = m."paper" AND strpos(s."folded", w.word) > 0))
      AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($4) AS w(word)
               WHERE strpos(m."folded", w.word) > 0 OR EXISTS (SELECT 1 FROM "sheet" s
                     WHERE s."paper" = m."paper" AND strpos(s."folded", w.word) > 0))
    ORDER BY CASE WHEN $12 = 'oldest' THEN m."day" END,
             CASE WHEN $12 = 'name' THEN m."folded" END,
             CASE WHEN $12 = 'added' THEN m."added" END DESC,
             m."day" DESC, m."id" DESC
    LIMIT $13 OFFSET $14"#;

pub fn find(person: &str, wanted: &Wanted, words: &Words) -> Result<Vec<Hit>> {
    let part = wanted.part.unwrap_or_default().clamp(0, 10_000);
    let show = match wanted.show.unwrap_or_default() {
        Show::All => "all",
        Show::Unread => "unread",
        Show::Twice => "twice",
    };
    let order = match wanted.order.unwrap_or_default() {
        Order::Newest => "newest",
        Order::Oldest => "oldest",
        Order::Name => "name",
        Order::Added => "added",
    };
    let rows: Vec<Found> = statement(FIND)
        .bind(person.to_owned())
        .bind(fresh())
        .bind(Json(words.wanted.clone()))
        .bind(Json(words.unwanted.clone()))
        .bind(wanted.sender)
        .bind(wanted.kind)
        .bind(wanted.tag)
        .bind(wanted.from.clone())
        .bind(wanted.to.clone())
        .bind(wanted.place)
        .bind(show.to_owned())
        .bind(order.to_owned())
        .bind(SHOWN)
        .bind(part * SHOWN)
        .rows()?;
    Ok(rows.into_iter().map(hit).collect())
}

fn hit(row: Found) -> Hit {
    let (id, paper, file, name, date, state, reason, pages, sender, kind, copies, total) = row;
    Hit {
        id,
        paper,
        file,
        name,
        date,
        state,
        reason,
        pages,
        sender,
        kind,
        copies,
        total,
    }
}

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub all: i64,
    pub waiting: i64,
    pub unread: i64,
    pub twice: i64,
    pub looking: bool,
}

pub fn state(person: &str) -> Result<State> {
    let counted: Option<(i64, i64, i64, i64)> = statement(
        r#"WITH "mine" AS (SELECT w."state", w."reason", w."print",
                  count(*) OVER (PARTITION BY w."print") AS "many"
               FROM "document" d JOIN "place" p ON p."id" = d."place"
               JOIN "paper" w ON w."id" = d."paper"
               WHERE d."person" = $1 AND p."person" = $1
                 AND (NOT p."mixed" OR p."checked" > $2))
           SELECT count(*), count(*) FILTER (WHERE "state" IN ('waiting', 'reading')),
                  count(*) FILTER (WHERE "state" = 'failed' OR "reason" IS NOT NULL),
                  count(*) FILTER (WHERE "print" IS NOT NULL AND "many" > 1) FROM "mine""#,
    )
    .bind(person.to_owned())
    .bind(fresh())
    .one()?;
    let looking = statement(
        r#"SELECT EXISTS (SELECT 1 FROM "source" WHERE "person" = $1
                          AND ("is_open" OR "walked" IS NULL))"#,
    )
    .bind(person.to_owned())
    .one::<(bool,)>()?;
    let (all, waiting, unread, twice) = counted.unwrap_or_default();
    Ok(State {
        all,
        waiting,
        unread,
        twice,
        looking: looking.is_some_and(|(looking,)| looking),
    })
}
