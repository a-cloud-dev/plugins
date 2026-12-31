use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::to_value;

use super::filter::Filter;
use crate::format::parted;
use crate::search::fits;
use crate::shelf::mine;
use crate::source::{fresh, lose, sight};

macro_rules! held {
    () => {
        r#", "held" AS (
        SELECT m.*, m."state" = 'done' AND length(m."settled") < 6 AND NOT m."aside" AS "open",
               to_char(m."added" AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS') AS "came",
               to_char(greatest(m."changed", m."added") AT TIME ZONE 'UTC',
                       'YYYY-MM-DD"T"HH24:MI:SS') AS "altered",
               (SELECT coalesce(jsonb_agg(t."label"), '[]') FROM "tagged" t WHERE t."document" = m."id")
                   || CASE WHEN m."state" = 'done' AND length(m."settled") < 6 AND NOT m."aside"
                           THEN '[0]'::jsonb ELSE '[]'::jsonb END AS "tags"
        FROM "mine" m)"#
    };
}

macro_rules! chosen {
    () => {
        r#", "chosen" AS (
        SELECT m.* FROM "held" m
        WHERE ($5->'marks' IS NULL OR $5->'marks' @> to_jsonb(m."mark"))
          AND ($5->'senders' IS NULL OR $5->'senders' @> to_jsonb(m."sender"))
          AND ($5->'kinds' IS NULL OR $5->'kinds' @> to_jsonb(m."kind"))
          AND NOT coalesce($5->'not_senders' @> to_jsonb(m."sender"), false)
          AND NOT coalesce($5->'not_kinds' @> to_jsonb(m."kind"), false)
          AND ($5->'has_sender' IS NULL OR $5->'has_sender' = to_jsonb(m."sender" IS NOT NULL))
          AND ($5->'has_kind' IS NULL OR $5->'has_kind' = to_jsonb(m."kind" IS NOT NULL))
          AND ($5->'is_open' IS NULL OR $5->'is_open' = to_jsonb(m."open"))
          AND ($5->'is_tagged' IS NULL OR $5->'is_tagged' = to_jsonb(m."tags" <> '[]'))
          AND ($5->'all_tags' IS NULL OR $5->'all_tags' <@ m."tags")
          AND ($5->'any_tags' IS NULL OR EXISTS (SELECT 1 FROM jsonb_array_elements(m."tags") AS e(tag)
                                                 WHERE $5->'any_tags' @> e.tag))
          AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements(m."tags") AS e(tag)
                          WHERE $5->'no_tags' @> e.tag)
          AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($5->'titles') AS e(word)
                          WHERE strpos(m."folded", e.word) = 0)
          AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements($5->'after') AS e(pair)
                          WHERE CASE e.pair->>0 WHEN 'created' THEN m."day" WHEN 'added' THEN m."came"
                                ELSE m."altered" END COLLATE "C" < e.pair->>1)
          AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements($5->'before') AS e(pair)
                          WHERE CASE e.pair->>0 WHEN 'created' THEN m."day" WHEN 'added' THEN m."came"
                                ELSE m."altered" END COLLATE "C" >= e.pair->>1)
          AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements($5->'parts') AS e(pair)
                          WHERE CASE e.pair->>0 WHEN 'created' THEN m."day" WHEN 'added' THEN m."came"
                                ELSE m."altered" END NOT LIKE e.pair->>1)
          AND ($5->'numbers' IS NULL OR coalesce($5->'numbers' @> to_jsonb(m."archived"), false))
          AND ($5->'is_numbered' IS NULL OR $5->'is_numbered' = to_jsonb(m."archived" IS NOT NULL))
          AND ($5->>'least' IS NULL OR coalesce(m."archived" >= ($5->>'least')::bigint, false))
          AND ($5->>'most' IS NULL OR coalesce(m."archived" <= ($5->>'most')::bigint, false))
          AND NOT ($5->>'is_empty')::boolean
          AND m."id" IN (SELECT "id" FROM "fits"))"#
    };
}

macro_rules! found {
    ($place:literal) => {
        concat!(
    mine!($place),
    fits!(),
    held!(),
    chosen!(),
    r#", "sorted" AS (
        SELECT m.*, CASE $6 WHEN 'created' THEN m."day" WHEN 'added' THEN m."came"
                   WHEN 'modified' THEN m."altered" WHEN 'title' THEN m."folded"
                   WHEN 'page_count' THEN to_char(m."pages", 'FM000000000')
                   WHEN 'archive_serial_number' THEN to_char(m."archived", 'FM000000000')
                   WHEN 'id' THEN to_char(m."mark", 'FM000000000000000000')
                   WHEN 'correspondent__name' THEN (SELECT l."folded" FROM "label" l WHERE l."id" = m."sender")
                   WHEN 'document_type__name' THEN (SELECT l."folded" FROM "label" l WHERE l."id" = m."kind")
                   END AS "key"
        FROM "chosen" m)
    SELECT m."id", m."mark", m."paper", m."file", m."name", m."day", m."came", m."altered",
           m."sender", m."kind", m."pages", m."tags", count(*) OVER (), m."archived", m."left"
    FROM "sorted" m WHERE m."mark" IS NOT NULL
    ORDER BY CASE WHEN $7 THEN m."key" END DESC NULLS LAST,
             CASE WHEN NOT $7 THEN m."key" END NULLS LAST, m."mark" DESC
    LIMIT $8 OFFSET $9"#
        )
    };
}

const FOUND: &str = found!(r#"d."place""#);
const AWAY: &str = found!(r#"-d."place""#);

const COUNTS: &str = concat!(
    mine!(),
    held!(),
    r#" SELECT x."label", count(*) FROM "held" m CROSS JOIN LATERAL (
            SELECT m."sender" UNION ALL SELECT m."kind"
            UNION ALL SELECT e::bigint FROM jsonb_array_elements_text(m."tags") AS e) AS x("label")
        WHERE x."label" IS NOT NULL GROUP BY x."label""#
);

pub struct Found {
    pub id: i64,
    pub mark: i64,
    pub paper: i64,
    pub file: String,
    pub name: String,
    pub day: String,
    pub came: String,
    pub altered: String,
    pub sender: Option<i64>,
    pub kind: Option<i64>,
    pub pages: i64,
    pub tags: Vec<i64>,
    pub archived: Option<i64>,
    pub left: Option<String>,
}

impl Found {
    pub fn title(&self) -> &str {
        parted(&self.name).0
    }

    pub fn is_open(&self) -> bool {
        self.tags.contains(&0)
    }
}

#[derive(Clone, Copy)]
pub struct Wish<'a> {
    pub order: &'a str,
    pub many: i64,
    pub from: i64,
    pub is_away: bool,
}

type Row = (
    i64,
    i64,
    i64,
    String,
    String,
    String,
    String,
    String,
    Option<i64>,
    Option<i64>,
    i64,
    Json<Vec<i64>>,
    i64,
    Option<i64>,
    Option<String>,
);

pub fn found(person: &str, filter: &Filter, wish: Wish<'_>) -> Result<(Vec<Found>, i64)> {
    let first = wish.order.split(',').next().unwrap_or_default().trim();
    let asked = to_value(filter).unwrap_or_default();
    let rows: Vec<Row> = statement(if wish.is_away { AWAY } else { FOUND })
        .bind(person.to_owned())
        .bind(fresh())
        .bind(Json(filter.search.atoms.clone()))
        .bind(filter.search.table.clone())
        .bind(Json(asked))
        .bind(first.trim_start_matches('-').to_owned())
        .bind(first.starts_with('-'))
        .bind(wish.many)
        .bind(wish.from)
        .rows()?;
    let total = rows.first().map_or(0, |row| row.12);
    let found = rows.into_iter().map(|row| {
        let (
            id,
            mark,
            paper,
            file,
            name,
            day,
            came,
            altered,
            sender,
            kind,
            pages,
            tags,
            _,
            archived,
            left,
        ) = row;
        Found {
            id,
            mark,
            paper,
            file,
            name,
            day,
            came,
            altered,
            sender,
            kind,
            pages,
            tags: tags.0,
            archived,
            left,
        }
    });
    Ok((found.collect(), total))
}

pub fn still_there(found: Vec<Found>) -> Result<Vec<Found>> {
    let files: Vec<String> = found.iter().map(|one| one.file.clone()).collect();
    let sight = sight(&files)?;
    let (seen, others): (Vec<Found>, Vec<Found>) = found
        .into_iter()
        .partition(|one| sight.open.contains(&one.file));
    let others = others.into_iter().map(|one| (one.id, one.file));
    let gone: Vec<(i64, String)> = others
        .filter(|(_, file)| sight.gone.contains(file))
        .collect();
    if !gone.is_empty() {
        lose(&gone)?;
    }
    Ok(seen)
}

pub fn counts(person: &str) -> Result<Vec<(i64, i64)>> {
    statement(COUNTS)
        .bind(person.to_owned())
        .bind(fresh())
        .rows()
}
