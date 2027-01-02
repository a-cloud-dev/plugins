use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::own::Sort;
use crate::pieces::by_few;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Own {
    pub id: i64,
    pub name: String,
    pub sort: Sort,
    pub text: String,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    pub sender: Option<String>,
    pub kind: Option<String>,
    pub date: Option<String>,
    pub cents: Option<i64>,
    pub currency: Option<String>,
    pub number: Option<String>,
    pub archived: Option<i64>,
    pub due: Option<String>,
    pub is_done: bool,
    pub is_sure: bool,
    pub is_away: bool,
    pub tags: Vec<String>,
    pub own: Vec<Own>,
}

const STATES: &str = r#"SELECT d."id", jsonb_build_object(
        'sender', CASE WHEN strpos(d."settled", 's') > 0 OR d."guessed_sender" IS NOT NULL
                       THEN s."name" ELSE w."facts"->>'sender' END,
        'kind', CASE WHEN strpos(d."settled", 'k') > 0 OR d."guessed_kind" IS NOT NULL
                     THEN coalesce(nullif(k."name", ''), k."code") ELSE w."facts"->>'kind' END,
        'date', CASE WHEN strpos(d."settled", 'd') > 0 THEN d."date" ELSE w."day" END,
        'cents', CASE WHEN strpos(d."settled", 'a') > 0 THEN d."amount"
                      ELSE (w."facts"->>'amount')::bigint END,
        'currency', CASE WHEN strpos(d."settled", 'a') > 0 THEN d."currency"
                         ELSE w."facts"->>'currency' END,
        'number', CASE WHEN strpos(d."settled", 'n') > 0 THEN d."number"
                       ELSE w."facts"->>'number' END,
        'archived', d."archived", 'due', t."day", 'is_done', coalesce(t."is_done", false),
        'is_sure', length(d."settled") = 6, 'is_away', d."away" IS NOT NULL,
        'tags', coalesce((SELECT jsonb_agg(l."name" ORDER BY l."folded") FROM "tagged" g
            JOIN "label" l ON l."id" = g."label" WHERE g."document" = d."id"), '[]'::jsonb),
        'own', coalesce((SELECT jsonb_agg(jsonb_build_object('id', f."id", 'name', f."name",
                'sort', f."sort", 'text', CASE WHEN f."sort" = 'choice'
                    THEN coalesce((SELECT c.one->>'name' FROM jsonb_array_elements(f."choices") AS c(one)
                                   WHERE c.one->>'id' = v."text" LIMIT 1), v."text")
                    ELSE v."text" END) ORDER BY f."id")
            FROM "value" v JOIN "slot" f ON f."id" = v."field"
            WHERE v."document" = d."id"), '[]'::jsonb))
    FROM "document" d JOIN "paper" w ON w."id" = d."paper"
    LEFT JOIN "deadline" t ON t."document" = d."id"
    LEFT JOIN "label" s ON s."id" = CASE WHEN strpos(d."settled", 's') > 0
                                         THEN d."sender" ELSE d."guessed_sender" END
    LEFT JOIN "label" k ON k."id" = CASE WHEN strpos(d."settled", 'k') > 0
                                         THEN d."kind" ELSE d."guessed_kind" END
    WHERE d."person" = $1
      AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#;

pub fn states(person: &str, ids: &[i64]) -> Result<BTreeMap<i64, Snapshot>> {
    let rows: Vec<(i64, Json<Snapshot>)> = by_few(ids, |ids| {
        statement(STATES)
            .bind(person.to_owned())
            .bind(Json(ids))
            .rows()
    })?;
    Ok(rows.into_iter().map(|(id, state)| (id, state.0)).collect())
}
