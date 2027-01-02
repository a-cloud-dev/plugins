use acloud::db::statement;
use acloud::prelude::*;

use super::{Order, Show, Wanted, count_away, with_inner};
use crate::search::{Search, fits};
use crate::source::fresh;

pub const SHOWN: i64 = 50;

#[derive(Clone)]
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

macro_rules! bare {
    () => {
        $crate::shelf::bare!(r#"d."place""#)
    };
    ($place:literal) => {
        concat!(r#"
        SELECT d."id", d."mark", d."paper", d."settled", d."added", d."aside",
               CASE WHEN strpos(d."settled", 's') > 0 THEN d."sender" ELSE d."guessed_sender" END AS "sender",
               CASE WHEN strpos(d."settled", 'k') > 0 THEN d."kind" ELSE d."guessed_kind" END AS "kind",
               CASE WHEN strpos(d."settled", 'k') = 0 AND d."guessed_kind" IS NULL THEN w."facts"->>'kind'
                    ELSE l."code" END AS "class", p."name" AS "place", p."source",
               CASE WHEN strpos(d."settled", 's') = 0 AND d."guessed_sender" IS NULL THEN w."facts"->>'sender'
                    END AS "named",
               CASE WHEN strpos(d."settled", 'a') > 0 THEN d."amount"
                    ELSE (w."facts"->>'amount')::bigint END AS "amount",
               CASE WHEN strpos(d."settled", 'n') > 0 THEN d."number" ELSE w."facts"->>'number' END AS "number",
               CASE WHEN strpos(d."settled", 'd') > 0 THEN d."date" ELSE w."day" END IS NOT NULL AS "dated",
               coalesce(CASE WHEN strpos(d."settled", 'd') > 0 THEN d."date" ELSE w."day" END,
                        to_char(w."changed", 'YYYY-MM-DD')) AS "day",
               w."file", w."name", w."folded", w."state", w."reason", w."pages",
               w."size", w."changed", w."version",
               CASE WHEN h."is_on" THEN d."archived" END AS "archived",
               CASE WHEN h."is_on" THEN lower(concat(h."prefix", CASE WHEN d."archived" < 100000
                    THEN to_char(d."archived", 'FM00000') ELSE d."archived"::text END)) END AS "label",
               to_char(d."away" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS') AS "left",
               CASE WHEN NOT t."is_done" THEN t."day" END AS "due",
               CASE WHEN w."print" IS NULL THEN 1
                    ELSE count(*) OVER (PARTITION BY w."print") END AS "copies"
        FROM "document" d JOIN "place" p ON p."id" = "#,
            $place, r#" JOIN "paper" w ON w."id" = d."paper"
        LEFT JOIN "deadline" t ON t."document" = d."id"
        LEFT JOIN "archive" h ON h."person" = $1
        LEFT JOIN "label" l ON l."id" = CASE WHEN strpos(d."settled", 'k') > 0 THEN d."kind" ELSE d."guessed_kind" END
        WHERE d."person" = $1 AND p."person" = $1"#)
    };
}

macro_rules! mine {
    () => {
        $crate::shelf::mine!(r#"d."place""#)
    };
    ($place:literal) => {
        concat!(
            r#"WITH "mine" AS ("#,
            $crate::shelf::bare!($place),
            r#" AND (NOT p."mixed" OR p."checked" > $2)"#,
            $crate::shelf::worded!(),
            ")"
        )
    };
}
pub(crate) use {bare, mine, worded};

macro_rules! find {
    ($place:literal) => {
        concat!(
            mine!($place),
            fits!(),
    r#"    SELECT m."id", m."paper", m."file", m."name", m."day", m."state", m."reason", m."pages",
           m."sender", m."kind", m."copies", count(*) OVER (),
           m."version"
    FROM "mine" m
    WHERE m."id" IN (SELECT "id" FROM "fits")
      AND ($5::bigint IS NULL OR m."sender" = $5)
      AND ($6::bigint IS NULL OR m."kind" = $6)
      AND ($15::text IS NULL OR m."class" = $15)
      AND ($16::bigint IS NULL OR m."id" = $16)
      AND ($7::jsonb IS NULL OR EXISTS (SELECT 1 FROM "tagged" t
               WHERE t."document" = m."id" AND t."label" IN (SELECT e::bigint FROM jsonb_array_elements_text($7) AS e)))
      AND ($8::text IS NULL OR m."day" >= $8) AND ($9::text IS NULL OR m."day" <= $9)
      AND ($10::bigint IS NULL OR EXISTS (SELECT 1 FROM "place" c WHERE c."id" = $10
               AND c."person" = $1 AND c."source" = m."source"
               AND (m."place" = c."name" OR starts_with(m."place", concat(c."name", ' / ')))))
      AND CASE $11 WHEN 'open' THEN m."state" = 'done' AND length(m."settled") < 6 AND NOT m."aside"
                   WHEN 'aside' THEN m."aside" AND length(m."settled") < 6
                   WHEN 'unread' THEN m."state" = 'failed' OR m."reason" IS NOT NULL
                   WHEN 'twice' THEN m."copies" > 1
                   WHEN 'due' THEN m."due" IS NOT NULL ELSE true END
    ORDER BY CASE WHEN $12 = 'due' THEN m."due" END,
             CASE WHEN $12 = 'oldest' THEN m."day" END,
             CASE WHEN $12 = 'name' THEN m."folded" END,
             CASE WHEN $12 = 'added' THEN m."added" END DESC,
             m."day" DESC, m."id" DESC
    LIMIT $13 OFFSET $14"#
        )
    };
}

const FIND: &str = find!(r#"d."place""#);
const FIND_AWAY: &str = find!(r#"-d."place""#);

pub fn find(person: &str, wanted: &Wanted, search: &Search) -> Result<Vec<Hit>> {
    let part = wanted.part.unwrap_or_default().clamp(0, 10_000);
    find_from(person, wanted, search, (part * SHOWN, SHOWN))
}

pub fn count(wanted: &Wanted) -> Result<i64> {
    let person = me()?.id;
    let hits = find(&person, wanted, &Search::wanted(&person, wanted)?)?;
    Ok(hits.first().map_or(0, |hit| hit.total))
}

pub fn find_from(
    person: &str,
    wanted: &Wanted,
    search: &Search,
    (from, many): (i64, i64),
) -> Result<Vec<Hit>> {
    let show = match wanted.show.unwrap_or_default() {
        Show::All => "all",
        Show::Open => "open",
        Show::Unread => "unread",
        Show::Twice => "twice",
        Show::Aside => "aside",
        Show::Due => "due",
        Show::Away => "away",
    };
    let usual = match show {
        "open" => Order::Added,
        "due" => Order::Due,
        _ => Order::Newest,
    };
    let order = match wanted.order.unwrap_or(usual) {
        Order::Newest => "newest",
        Order::Oldest => "oldest",
        Order::Name => "name",
        Order::Added => "added",
        Order::Due => "due",
    };
    let some = |id: Option<i64>| id.filter(|id| *id != 0);
    let rows: Vec<Found> = statement(if show == "away" { FIND_AWAY } else { FIND })
        .bind(person.to_owned())
        .bind(fresh())
        .bind(Json(search.atoms.clone()))
        .bind(search.table.clone())
        .bind(some(wanted.sender))
        .bind(some(wanted.kind))
        .bind(with_inner(person, some(wanted.tag))?)
        .bind(wanted.from.clone())
        .bind(wanted.to.clone())
        .bind(wanted.place)
        .bind(show.to_owned())
        .bind(order.to_owned())
        .bind(many)
        .bind(from)
        .bind(wanted.class.map(|class| class.name().to_owned()))
        .bind(wanted.one)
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
    pub due: i64,
    pub away: i64,
    pub looking: bool,
    pub ordering: bool,
}

type Counted = (i64, i64, i64, i64, i64, i64, i64, bool);

pub fn state(person: &str) -> Result<State> {
    let counted: Option<Counted> = statement(concat!(
        r#"WITH "mine" AS (SELECT w."state", w."reason", w."print",
                  length(d."settled") < 6 AS "open", d."aside",
                  EXISTS (SELECT 1 FROM "deadline" t WHERE t."document" = d."id"
                          AND NOT t."is_done") AS "due", d."taught" IS NOT NULL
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
                  count(*) FILTER (WHERE "due"),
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
    let (all, waiting, unread, twice, open, aside, due, ordering) = counted.unwrap_or_default();
    Ok(State {
        all,
        waiting,
        unread,
        twice,
        open,
        aside,
        due,
        away: count_away(person)?,
        ordering,
        looking: looking.is_some_and(|(looking,)| looking),
    })
}
