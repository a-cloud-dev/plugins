use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;

use super::meant::Search;
use crate::shelf::bare;

macro_rules! light {
    ($text:literal) => {
        concat!(
            "replace(replace(replace(replace(replace(replace(replace(replace(replace(replace(replace(replace(lower(",
            $text,
            "), 'ä', 'a'), 'ö', 'o'), 'ü', 'u'), 'Ä', 'a'), 'Ö', 'o'), 'Ü', 'u'), 'ß', 'ss'),",
            " 'é', 'e'), 'è', 'e'), 'á', 'a'), 'ç', 'c'), 'ñ', 'n')"
        )
    };
}

macro_rules! fits {
    () => {
        concat!(
            r#",
    "atom" AS (
        SELECT (e.a->>'at')::int AS "at", e.a->>'sort' AS "sort", e.a->>'word' AS "word",
               e.a->'ids' AS "ids", e.a->'texts' AS "texts", (e.a->>'least')::bigint AS "least",
               (e.a->>'most')::bigint AS "most", (e.a->>'field')::bigint AS "field",
               (e.a->>'is_empty')::boolean AS "is_empty"
        FROM jsonb_array_elements($3) AS e(a)),
    "said" AS (
        SELECT m."id", a."at" FROM "mine" m JOIN "atom" a ON coalesce(CASE
            WHEN a."sort" IN ('word', 'name') THEN NOT a."is_empty" AND (strpos(m."folded", a."word") > 0
                OR (a."sort" = 'word' AND m."archived" IS NOT NULL AND m."label" = a."word"))
            WHEN a."sort" = 'archive' THEN CASE WHEN a."is_empty" THEN m."archived" IS NULL
                ELSE m."archived" BETWEEN coalesce(a."least", 0) AND coalesce(a."most", m."archived") END
            WHEN a."sort" = 'due' THEN CASE WHEN a."is_empty" THEN m."due" IS NULL
                ELSE replace(m."due", '-', '')::bigint
                    BETWEEN coalesce(a."least", 0) AND coalesce(a."most", 99999999) END
            WHEN a."sort" = 'note' THEN a."is_empty" AND NOT EXISTS (SELECT 1 FROM "note" n
                WHERE n."document" = m."id")
            WHEN a."sort" = 'text' THEN a."is_empty" AND NOT EXISTS (SELECT 1 FROM "sheet" h
                WHERE h."paper" = m."paper" AND h."folded" <> '')
            WHEN a."sort" = 'sender' THEN CASE WHEN a."is_empty" THEN m."sender" IS NULL AND m."named" IS NULL
                WHEN m."sender" IS NULL THEN strpos("#,
            $crate::search::light!(r#"m."named""#),
            r#", a."word") > 0 ELSE a."ids" @> to_jsonb(m."sender") END
            WHEN a."sort" = 'kind' THEN CASE WHEN a."is_empty" THEN m."kind" IS NULL AND m."class" IS NULL
                ELSE coalesce(a."ids" @> to_jsonb(m."kind"), false)
                    OR coalesce(a."texts" @> to_jsonb(m."class"), false) END
            WHEN a."sort" = 'tag' THEN a."is_empty" <> EXISTS (SELECT 1 FROM "tagged" t
                WHERE t."document" = m."id" AND (a."is_empty" OR a."ids" @> to_jsonb(t."label")))
            WHEN a."sort" = 'folder' THEN NOT a."is_empty" AND strpos("#,
            $crate::search::light!(r#"m."place""#),
            r#", a."word") > 0
            WHEN a."sort" = 'number' THEN CASE WHEN a."is_empty" THEN coalesce(m."number", '') = ''
                ELSE strpos("#,
            $crate::search::light!(r#"m."number""#),
            r#", a."word") > 0 END
            WHEN a."sort" = 'amount' THEN CASE WHEN a."is_empty" THEN m."amount" IS NULL
                ELSE m."amount" BETWEEN coalesce(a."least", m."amount") AND coalesce(a."most", m."amount") END
            WHEN a."sort" = 'day' AND a."is_empty" THEN NOT m."dated"
            WHEN a."sort" = 'day' THEN replace(m."day", '-', '')::bigint
                BETWEEN coalesce(a."least", 0) AND coalesce(a."most", 99999999)
            WHEN a."sort" = 'added' THEN NOT a."is_empty" AND to_char(m."added", 'YYYYMMDD')::bigint
                BETWEEN coalesce(a."least", 0) AND coalesce(a."most", 99999999)
            WHEN a."is_empty" THEN NOT EXISTS (SELECT 1 FROM "value" v
                    WHERE v."document" = m."id" AND v."field" = a."field")
                AND NOT EXISTS (SELECT 1 FROM "link" k
                    WHERE k."field" = a."field" AND m."id" IN (k."document", k."other"))
            ELSE EXISTS (SELECT 1 FROM "value" v WHERE v."document" = m."id" AND v."field" = a."field"
                AND (a."word" = '' OR strpos(v."folded", a."word") > 0)
                AND (a."texts" = '[]' OR a."texts" @> to_jsonb(v."text"))
                AND (a."least" IS NULL OR v."amount" >= a."least")
                AND (a."most" IS NULL OR v."amount" <= a."most")) END, false)
        UNION
        SELECT m."id", a."at" FROM "mine" m JOIN "sheet" s ON s."paper" = m."paper"
        JOIN "atom" a ON a."sort" IN ('word', 'text') AND NOT a."is_empty"
            AND strpos(s."folded", a."word") > 0
        UNION
        SELECT m."id", a."at" FROM "mine" m JOIN "note" n ON n."document" = m."id"
        JOIN "atom" a ON a."sort" IN ('word', 'note') AND NOT a."is_empty"
            AND strpos(n."folded", a."word") > 0),
    "mask" AS (SELECT "id", sum(1 << "at")::int AS "mask" FROM "said" GROUP BY "id"),
    "fits" AS (SELECT m."id" FROM "mine" m LEFT JOIN "mask" k ON k."id" = m."id"
               WHERE substr($4, coalesce(k."mask", 0) + 1, 1) = '1')
"#
        )
    };
}
pub(crate) use {fits, light};

const FITTING: &str = concat!(
    r#"WITH "mine" AS ("#,
    bare!(),
    r#" AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e))"#,
    fits!(),
    r#"SELECT "id" FROM "fits""#
);

pub fn fitting(person: &str, ids: &[i64], search: &Search) -> Result<BTreeSet<i64>> {
    if search.atoms.is_empty() {
        return Ok(ids.iter().copied().collect());
    }
    let rows: Vec<(i64,)> = statement(FITTING)
        .bind(person.to_owned())
        .bind(Json(ids.to_vec()))
        .bind(Json(search.atoms.clone()))
        .bind(search.table.clone())
        .rows()?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}
