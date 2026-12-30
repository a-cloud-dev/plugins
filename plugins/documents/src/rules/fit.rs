use acloud::db::statement;
use acloud::prelude::*;

use super::Moment;
use crate::model::Rule;
use crate::own::{trial, worth};
use crate::shelf::with_inner;
use crate::words::Words;

pub struct Met {
    pub id: i64,
    pub is_sure: bool,
    pub is_new: bool,
    pub is_loud: bool,
}

const FIT: &str = concat!(
    r#"WITH "it" AS (
    SELECT d."id", d."settled", d."paper", d."place", d."passed", d."added", d."changed",
           CASE WHEN strpos(d."settled", 's') > 0 THEN d."sender" ELSE d."guessed_sender" END AS "sender",
           CASE WHEN strpos(d."settled", 'k') > 0 THEN d."kind" ELSE d."guessed_kind" END AS "kind",
           CASE WHEN strpos(d."settled", 'k') = 0 AND d."guessed_kind" IS NULL
                THEN w."facts"->>'kind' END AS "class",
           CASE WHEN $11 = 'own' THEN (SELECT o."text" FROM "value" o
                    WHERE o."document" = d."id" AND o."field" = $15)
                WHEN $11 = 'added' THEN to_char(d."added" AT TIME ZONE $12, 'YYYY-MM-DD')
                WHEN strpos(d."settled", 'd') > 0 THEN d."date" ELSE w."day" END AS "day",
           w."folded"
    FROM "document" d JOIN "paper" w ON w."id" = d."paper"
    WHERE d."person" = $1 AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)),
"until" AS (
    SELECT to_char((now() AT TIME ZONE $12) - interval '8 hours' - $13 * interval '1 day', 'YYYY-MM-DD') AS "last",
           to_char((now() AT TIME ZONE $12) - interval '30 days' - $13 * interval '1 day', 'YYYY-MM-DD') AS "first")
SELECT i."id",
       ($3::bigint IS NULL OR strpos(i."settled", 's') > 0)
           AND ($4::bigint IS NULL OR strpos(i."settled", 'k') > 0)
           AND ($9 <> 'day' OR $11 <> 'date' OR strpos(i."settled", 'd') > 0),
       f."id" IS NULL OR ($9 = 'changed' AND i."changed" > f."at"),
       (coalesce(i."passed" > $10, false)
           OR (i."added" > $10 AND coalesce(i."added" > s."since", false)))
           AND ($9 <> 'day' OR i."day" >= u."first")
FROM "it" i CROSS JOIN "until" u
JOIN "place" p ON p."id" = i."place" JOIN "source" s ON s."id" = p."source"
LEFT JOIN "followed" f ON f."document" = i."id" AND f."rule" = $14
WHERE (f."id" IS NULL OR f."is_open" OR ($9 = 'changed' AND i."changed" > f."at"))
  AND CASE $9 WHEN 'changed' THEN i."changed" > $10 WHEN 'day' THEN i."day" <= u."last" ELSE true END
  AND ($3 IS NULL OR i."sender" = $3)
  AND ($4 IS NULL OR i."kind" = $4
       OR i."class" = (SELECT l."code" FROM "label" l WHERE l."id" = $4))
  AND ($5::jsonb IS NULL OR EXISTS (SELECT 1 FROM "tagged" t
           WHERE t."document" = i."id" AND t."label" IN (SELECT e::bigint FROM jsonb_array_elements_text($5) AS e)))"#,
    worth!(r#"i."id""#, "$16", "$17", "$18", "$19", "$20"),
    r#"
  AND ($6::bigint IS NULL OR EXISTS (SELECT 1 FROM "place" c WHERE c."id" = $6
           AND c."person" = $1 AND c."source" = p."source"
           AND (p."id" = c."id" OR starts_with(p."name", concat(c."name", ' / ')))))
  AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($7) AS a(word)
      WHERE strpos(i."folded", a.word) = 0 AND NOT EXISTS (SELECT 1 FROM "sheet" h
          WHERE h."paper" = i."paper" AND strpos(h."folded", a.word) > 0))
  AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($8) AS b(word)
      WHERE strpos(i."folded", b.word) > 0 OR EXISTS (SELECT 1 FROM "sheet" h
          WHERE h."paper" = i."paper" AND strpos(h."folded", b.word) > 0))"#
);

pub fn met(rule: &Rule, ids: &[i64]) -> Result<Vec<Met>> {
    let words = Words::of(&rule.words);
    let bounds = (rule.if_least.as_deref(), rule.if_most.as_deref());
    let trial = trial(
        &rule.person,
        rule.if_field,
        rule.if_holds.as_deref(),
        bounds,
    )?;
    let rows: Vec<(i64, bool, bool, bool)> = statement(FIT)
        .bind(rule.person.clone())
        .bind(Json(ids.to_vec()))
        .bind(rule.sender)
        .bind(rule.is_kind)
        .bind(with_inner(&rule.person, rule.has_tag)?)
        .bind(rule.place)
        .bind(Json(words.wanted))
        .bind(Json(words.unwanted))
        .bind(Moment::named(&rule.moment).name().to_owned())
        .bind(rule.made)
        .bind(rule.base.clone())
        .bind(if rule.zone.is_empty() {
            "UTC".to_owned()
        } else {
            rule.zone.clone()
        })
        .bind(rule.days)
        .bind(rule.id.get())
        .bind(rule.day_field)
        .bind(trial.field)
        .bind(trial.holds)
        .bind(trial.is_exact)
        .bind(trial.least)
        .bind(trial.most)
        .rows()?;
    let met = rows.into_iter().map(|(id, is_sure, is_new, is_loud)| Met {
        id,
        is_sure,
        is_new,
        is_loud,
    });
    Ok(met.collect())
}
