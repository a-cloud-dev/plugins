use acloud::db::statement;
use acloud::pages::{Answer, data, done};
use acloud::prelude::*;

use crate::due::{self, Set};
use crate::history::{By, acting, noting};
use crate::order::ORDER;
use crate::parts;
use crate::pieces::by_few;

const AT_ONCE: usize = 200;

#[data]
#[derive(Clone, Debug, Default)]
pub struct Worth {
    pub field: i64,
    pub text: String,
    pub folded: String,
    pub amount: Option<i64>,
}

#[data]
#[derive(Clone, Debug, Default)]
pub struct Was {
    pub id: i64,
    pub sender: Option<i64>,
    pub kind: Option<i64>,
    pub date: Option<String>,
    pub amount: Option<i64>,
    pub currency: Option<String>,
    pub number: Option<String>,
    pub settled: String,
    pub tags: Vec<i64>,
    #[serde(default)]
    pub own: Vec<Worth>,
    #[serde(default)]
    pub due: Option<Set>,
}

type Row = (
    i64,
    Option<i64>,
    Option<i64>,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<String>,
    String,
    Json<Vec<i64>>,
    Json<Vec<Worth>>,
    Option<Json<Set>>,
);

pub fn changed(past: Option<i64>) -> Result<Answer> {
    past.map_or_else(|| Ok(done()), |past| data(&past))
}

pub fn keep_past(ids: &[i64], is_clearing: bool) -> Result<Option<i64>> {
    if ids.len() > AT_ONCE {
        return Err(Error::invalid("these are too many at once"));
    }
    if ids.len() < 2 {
        return Ok(None);
    }
    if is_clearing {
        return Err(Error::invalid("several documents need a value"));
    }
    let person = me()?.id;
    let rows: Vec<Row> = by_few(ids, |ids| {
        statement(
            r#"SELECT d."id", d."sender", d."kind", d."date", d."amount", d."currency", d."number",
                  d."settled",
                  coalesce((SELECT jsonb_agg(t."label") FROM "tagged" t
                      WHERE t."document" = d."id"), '[]'::jsonb),
                  coalesce((SELECT jsonb_agg(jsonb_build_object('field', v."field",
                      'text', v."text", 'folded', v."folded", 'amount', v."amount"))
                      FROM "value" v WHERE v."document" = d."id"), '[]'::jsonb),
                  (SELECT jsonb_build_object('document', t."document", 'day', t."day",
                      'ahead', t."ahead", 'zone', t."zone", 'done', t."is_done")
                      FROM "deadline" t WHERE t."document" = d."id")
           FROM "document" d WHERE d."person" = $1
             AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
        )
        .bind(person.clone())
        .bind(Json(ids))
        .rows()
    })?;
    let held = rows.into_iter().map(was).collect::<Vec<_>>();
    statement(r#"DELETE FROM "past" WHERE "person" = $1"#)
        .bind(person.clone())
        .execute()?;
    let kept = statement(
        r#"INSERT INTO "past" ("person", "made", "held") VALUES ($1, $2, $3) RETURNING "id""#,
    )
    .bind(person)
    .bind(Timestamp::now())
    .bind(Json(held))
    .one::<(i64,)>()?;
    Ok(kept.map(|(id,)| id))
}

fn was(row: Row) -> Was {
    let (id, sender, kind, date, amount, currency, number, settled, tags, own, due) = row;
    Was {
        id,
        sender,
        kind,
        date,
        amount,
        currency,
        number,
        settled,
        tags: tags.0,
        own: own.0,
        due: due.map(|due| due.0),
    }
}

pub fn bring_past(past: i64) -> Result<()> {
    let person = me()?.id;
    let held: Option<(Json<Vec<Was>>,)> =
        statement(r#"DELETE FROM "past" WHERE "id" = $1 AND "person" = $2 RETURNING "held""#)
            .bind(past)
            .bind(person.clone())
            .one()?;
    let Some((Json(held),)) = held else {
        return Err(Error::conflict("this cannot be undone any more"));
    };
    let ids: Vec<i64> = held.iter().map(|was| was.id).collect();
    acting(By::Undo, || {
        noting(&person, &ids, || put_back(&person, (past, &ids), &held))
    })?;
    parts::tell(ORDER, "")
}

fn put_back(person: &str, (past, ids): (i64, &[i64]), held: &[Was]) -> Result<()> {
    for text in [FIELDS, NO_TAGS, TAGS, NO_VALUES, VALUES] {
        statement(text)
            .bind(person.to_owned())
            .bind(Json(held.to_vec()))
            .execute()?;
    }
    statement(
        r#"UPDATE "document" SET "taught" = $3 WHERE "person" = $1
           AND "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .bind(Timestamp::now())
    .execute()?;
    statement(r#"DELETE FROM "note" WHERE "past" = $1"#)
        .bind(past)
        .execute()?;
    due::clear(person, ids)?;
    due::put(
        person,
        held.iter().filter_map(|was| was.due.clone()).collect(),
    )
}

const FIELDS: &str = r#"UPDATE "document" SET
        "sender" = (SELECT l."id" FROM "label" l
            WHERE l."person" = $1 AND l."id" = (e.was->>'sender')::bigint),
        "kind" = (SELECT l."id" FROM "label" l
            WHERE l."person" = $1 AND l."id" = (e.was->>'kind')::bigint),
        "date" = e.was->>'date', "amount" = (e.was->>'amount')::bigint,
        "currency" = e.was->>'currency', "number" = e.was->>'number',
        "settled" = e.was->>'settled', "before" = NULL, "is_stale" = true
    FROM jsonb_array_elements($2) AS e(was)
    WHERE "document"."person" = $1 AND "document"."id" = (e.was->>'id')::bigint"#;

const NO_TAGS: &str = r#"DELETE FROM "tagged" USING "document" d
    WHERE d."id" = "tagged"."document" AND d."person" = $1
      AND d."id" IN (SELECT (e->>'id')::bigint FROM jsonb_array_elements($2) AS e)"#;

const TAGS: &str = r#"INSERT INTO "tagged" ("document", "label")
    SELECT d."id", l."id" FROM jsonb_array_elements($2) AS e(was)
    JOIN "document" d ON d."id" = (e.was->>'id')::bigint
    JOIN "label" l ON l."person" = d."person" AND e.was->'tags' @> to_jsonb(l."id")
    WHERE d."person" = $1 ON CONFLICT ("document", "label") DO NOTHING"#;

const NO_VALUES: &str = r#"DELETE FROM "value" USING "document" d, "slot" f
    WHERE d."id" = "value"."document" AND f."id" = "value"."field" AND d."person" = $1
      AND d."id" IN (SELECT (e->>'id')::bigint FROM jsonb_array_elements($2) AS e)"#;

const VALUES: &str = r#"INSERT INTO "value" ("document", "field", "text", "folded", "amount")
    SELECT d."id", f."id", o.own->>'text', o.own->>'folded', (o.own->>'amount')::bigint
    FROM jsonb_array_elements($2) AS e(was)
    CROSS JOIN LATERAL jsonb_array_elements(e.was->'own') AS o(own)
    JOIN "document" d ON d."id" = (e.was->>'id')::bigint
    JOIN "slot" f ON f."person" = d."person" AND f."id" = (o.own->>'field')::bigint
    WHERE d."person" = $1 ON CONFLICT ("document", "field") DO NOTHING"#;
