use acloud::db::statement;
use acloud::prelude::*;

use super::{Order, Show, Wanted, with_inner};
use crate::own::{trial, worth};
use crate::source::fresh;
use crate::words::Words;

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
    pub version: String,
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
    String,
);

macro_rules! worded {
    () => {
        r#" AND (NOT w."wordless" OR d."settled" <> '' OR EXISTS (SELECT 1 FROM "desk" k
             JOIN "place" b ON b."person" = k."person" AND b."folder" = k."folder"
             WHERE k."person" = $1 AND b."source" = p."source"
               AND (p."id" = b."id" OR starts_with(p."name", concat(b."name", ' / ')))))"#
    };
}

macro_rules! mine {
    () => {
        concat!(
            r#"WITH "mine" AS (
        SELECT d."id", d."mark", d."paper", d."settled", d."added", d."aside",
               CASE WHEN strpos(d."settled", 's') > 0 THEN d."sender" ELSE d."guessed_sender" END AS "sender",
               CASE WHEN strpos(d."settled", 'k') > 0 THEN d."kind" ELSE d."guessed_kind" END AS "kind",
               CASE WHEN strpos(d."settled", 'k') = 0 AND d."guessed_kind" IS NULL THEN w."facts"->>'kind'
                    ELSE l."code" END AS "class", p."name" AS "place", p."source",
               coalesce(CASE WHEN strpos(d."settled", 'd') > 0 THEN d."date" ELSE w."day" END,
                        to_char(w."changed", 'YYYY-MM-DD')) AS "day",
               w."file", w."name", w."folded", w."state", w."reason", w."pages",
               w."size", w."changed", w."version",
               CASE WHEN w."print" IS NULL THEN 1
                    ELSE count(*) OVER (PARTITION BY w."print") END AS "copies"
        FROM "document" d JOIN "place" p ON p."id" = d."place" JOIN "paper" w ON w."id" = d."paper"
        LEFT JOIN "label" l ON l."id" = CASE WHEN strpos(d."settled", 'k') > 0 THEN d."kind" ELSE d."guessed_kind" END
        WHERE d."person" = $1 AND p."person" = $1 AND (NOT p."mixed" OR p."checked" > $2)"#,
            $crate::shelf::worded!(),
            ")"
        )
    };
}
pub(crate) use {mine, worded};

macro_rules! said {
    () => {
        r#",
    "word" AS (
        (SELECT w.word AS "text", w.place AS "at", true AS "wanted"
         FROM jsonb_array_elements_text($3) WITH ORDINALITY AS w(word, place) LIMIT 8)
        UNION ALL
        (SELECT w.word, w.place, false
         FROM jsonb_array_elements_text($4) WITH ORDINALITY AS w(word, place) LIMIT 8)),
    "said" AS (
        SELECT m."id", w."at", w."wanted"
        FROM "mine" m JOIN "word" w ON strpos(m."folded", w."text") > 0
        UNION
        SELECT m."id", w."at", w."wanted"
        FROM "mine" m JOIN "sheet" s ON s."paper" = m."paper"
        JOIN "word" w ON strpos(s."folded", w."text") > 0),
    "met" AS (SELECT "id", count(*) AS "many" FROM "said" WHERE "wanted" GROUP BY "id")
"#
    };
}
pub(crate) use said;

const FIND: &str = concat!(
    mine!(),
    said!(),
    r#"    SELECT m."id", m."paper", m."file", m."name", m."day", m."state", m."reason", m."pages",
           m."sender", m."kind", m."copies", count(*) OVER (),
           m."version"
    FROM "mine" m
    WHERE ($5::bigint IS NULL OR m."sender" = $5)
      AND ($6::bigint IS NULL OR m."kind" = $6)
      AND ($15::text IS NULL OR m."class" = $15)
      AND ($16::bigint IS NULL OR m."id" = $16)
      AND ($7::jsonb IS NULL OR EXISTS (SELECT 1 FROM "tagged" t
               WHERE t."document" = m."id" AND t."label" IN (SELECT e::bigint FROM jsonb_array_elements_text($7) AS e)))
      AND ($8::text IS NULL OR m."day" >= $8) AND ($9::text IS NULL OR m."day" <= $9)
      AND ($10::bigint IS NULL OR EXISTS (SELECT 1 FROM "place" c WHERE c."id" = $10
               AND c."person" = $1 AND c."source" = m."source"
               AND (m."place" = c."name" OR starts_with(m."place", concat(c."name", ' / ')))))
"#,
    worth!(r#"m."id""#, "$17", "$18", "$19", "$20", "$21"),
    r#"
      AND CASE $11 WHEN 'open' THEN m."state" = 'done' AND length(m."settled") < 6 AND NOT m."aside"
                   WHEN 'aside' THEN m."aside" AND length(m."settled") < 6
                   WHEN 'unread' THEN m."state" = 'failed' OR m."reason" IS NOT NULL
                   WHEN 'twice' THEN m."copies" > 1 ELSE true END
      AND ((SELECT count(*) FROM "word" WHERE "wanted") = 0 OR m."id" IN (SELECT "id"
               FROM "met" WHERE "many" = (SELECT count(*) FROM "word" WHERE "wanted")))
      AND m."id" NOT IN (SELECT "id" FROM "said" WHERE NOT "wanted")
    ORDER BY CASE WHEN $12 = 'oldest' THEN m."day" END,
             CASE WHEN $12 = 'name' THEN m."folded" END,
             CASE WHEN $12 = 'added' THEN m."added" END DESC,
             m."day" DESC, m."id" DESC
    LIMIT $13 OFFSET $14"#
);

pub fn find(person: &str, wanted: &Wanted, words: &Words) -> Result<Vec<Hit>> {
    let part = wanted.part.unwrap_or_default().clamp(0, 10_000);
    find_from(person, wanted, words, part * SHOWN)
}

pub fn count(wanted: &Wanted) -> Result<i64> {
    let hits = find(&me()?.id, wanted, &Words::of(&wanted.words))?;
    Ok(hits.first().map_or(0, |hit| hit.total))
}

pub fn find_from(person: &str, wanted: &Wanted, words: &Words, from: i64) -> Result<Vec<Hit>> {
    let show = match wanted.show.unwrap_or_default() {
        Show::All => "all",
        Show::Open => "open",
        Show::Unread => "unread",
        Show::Twice => "twice",
        Show::Aside => "aside",
    };
    let usual = if show == "open" {
        Order::Added
    } else {
        Order::Newest
    };
    let order = match wanted.order.unwrap_or(usual) {
        Order::Newest => "newest",
        Order::Oldest => "oldest",
        Order::Name => "name",
        Order::Added => "added",
    };
    let least = (wanted.least.as_deref(), wanted.most.as_deref());
    let trial = trial(person, wanted.field, wanted.holds.as_deref(), least)?;
    let rows: Vec<Found> = statement(FIND)
        .bind(person.to_owned())
        .bind(fresh())
        .bind(Json(words.wanted.clone()))
        .bind(Json(words.unwanted.clone()))
        .bind(wanted.sender)
        .bind(wanted.kind)
        .bind(with_inner(person, wanted.tag)?)
        .bind(wanted.from.clone())
        .bind(wanted.to.clone())
        .bind(wanted.place)
        .bind(show.to_owned())
        .bind(order.to_owned())
        .bind(SHOWN)
        .bind(from)
        .bind(wanted.class.map(|class| class.name().to_owned()))
        .bind(wanted.one)
        .bind(trial.field)
        .bind(trial.holds)
        .bind(trial.is_exact)
        .bind(trial.least)
        .bind(trial.most)
        .rows()?;
    Ok(rows.into_iter().map(hit).collect())
}

fn hit(row: Found) -> Hit {
    let (id, paper, file, name, date, state, reason, pages, sender, kind, copies, total, version) =
        row;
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
        version,
    }
}

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub all: i64,
    pub waiting: i64,
    pub unread: i64,
    pub twice: i64,
    pub open: i64,
    pub aside: i64,
    pub looking: bool,
    pub ordering: bool,
}

pub fn state(person: &str) -> Result<State> {
    let counted: Option<(i64, i64, i64, i64, i64, i64, bool)> = statement(concat!(
        r#"WITH "mine" AS (SELECT w."state", w."reason", w."print",
                  length(d."settled") < 6 AS "open", d."aside", d."taught" IS NOT NULL
                      OR (d."is_stale" AND w."state" = 'done') AS "stale",
                  count(*) OVER (PARTITION BY w."print") AS "many"
               FROM "document" d JOIN "place" p ON p."id" = d."place"
               JOIN "paper" w ON w."id" = d."paper"
               WHERE d."person" = $1 AND p."person" = $1
                 AND (NOT p."mixed" OR p."checked" > $2)"#,
        worded!(),
        r#")
           SELECT count(*), count(*) FILTER (WHERE "state" IN ('waiting', 'reading')),
                  count(*) FILTER (WHERE "state" = 'failed' OR "reason" IS NOT NULL),
                  count(*) FILTER (WHERE "print" IS NOT NULL AND "many" > 1),
                  count(*) FILTER (WHERE "state" = 'done' AND "open" AND NOT "aside"),
                  count(*) FILTER (WHERE "open" AND "aside"),
                  coalesce(bool_or("stale"), false) FROM "mine""#
    ))
    .bind(person.to_owned())
    .bind(fresh())
    .one()?;
    let looking = statement(
        r#"SELECT EXISTS (SELECT 1 FROM "source" WHERE "person" = $1
                          AND ("is_open" OR "walked" IS NULL))"#,
    )
    .bind(person.to_owned())
    .one::<(bool,)>()?;
    let (all, waiting, unread, twice, open, aside, ordering) = counted.unwrap_or_default();
    Ok(State {
        all,
        waiting,
        unread,
        twice,
        open,
        aside,
        ordering,
        looking: looking.is_some_and(|(looking,)| looking),
    })
}
