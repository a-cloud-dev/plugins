use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

#[derive(Default)]
pub(super) struct Before {
    pub is_taken: bool,
    pub card: Option<Id>,
    pub uri: Option<String>,
}

pub(super) struct Return<'a> {
    pub card: Id,
    pub book: Id,
    pub uri: &'a str,
    pub uid: &'a str,
}

pub(super) fn before(wanted: &[(Id, &str, Option<String>)]) -> Result<Vec<Before>> {
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let asked: Vec<Value> = wanted
        .iter()
        .enumerate()
        .map(|(at, (book, uid, uri))| json!({"at": at, "book": book, "uid": uid, "uri": uri}))
        .collect();
    let rows: Vec<(bool, Option<Id>, Option<String>)> = statement(
        "WITH asked AS MATERIALIZED (
           SELECT (w.value ->> 'at')::int AS at, (w.value ->> 'book')::bigint AS book,
             w.value ->> 'uid' AS uid, w.value ->> 'uri' AS uri
           FROM jsonb_array_elements($1) AS w),
         trace AS MATERIALIZED (
           SELECT DISTINCT ON (o.book, o.uid) o.book, o.uid, o.card, o.uri FROM gone o
           WHERE o.book = ANY(ARRAY(SELECT DISTINCT a.book FROM asked a))
             AND o.uid = ANY(ARRAY(SELECT a.uid FROM asked a)) AND o.card IS NOT NULL
           ORDER BY o.book, o.uid, o.turn DESC)
         SELECT taken.id IS NOT NULL, CASE WHEN alive.id IS NULL THEN t.card END,
           CASE WHEN held.id IS NULL THEN t.uri END
         FROM asked a
         LEFT JOIN trace t ON t.book = a.book AND t.uid = a.uid
         LEFT JOIN LATERAL (SELECT c.id FROM card c
           WHERE c.book = a.book AND c.uri = a.uri LIMIT 1) AS taken ON true
         LEFT JOIN LATERAL (SELECT c.id FROM card c WHERE c.id = t.card LIMIT 1) AS alive ON true
         LEFT JOIN LATERAL (SELECT c.id FROM card c
           WHERE c.book = t.book AND c.uri = t.uri LIMIT 1) AS held ON true
         ORDER BY a.at",
    )
    .bind(Json(json!(asked)))
    .rows()?;
    let mut given = BTreeSet::new();
    let found = rows.into_iter().map(|(is_taken, card, uri)| Before {
        is_taken,
        card: card.filter(|card| given.insert(*card)),
        uri,
    });
    Ok(found.collect())
}

pub(super) fn hold(places: &[Return<'_>]) -> Result<()> {
    if places.is_empty() {
        return Ok(());
    }
    let rows: Vec<Value> = places
        .iter()
        .map(|one| json!({"id": one.card, "book": one.book, "uri": one.uri, "uid": one.uid}))
        .collect();
    statement(
        "INSERT INTO card (id, book, uri, uid, scope, etag, turn, private, size, data,
           picture_at, picture_size, name, first, last, letter_first, letter_last, company,
           department, job, email, phone, city, starred, labels, keys, haystack, changed_at)
         OVERRIDING SYSTEM VALUE
         SELECT (r.value ->> 'id')::bigint, (r.value ->> 'book')::bigint, r.value ->> 'uri',
           r.value ->> 'uid', 0, '', 0, false, 0, '', 0, 0, '', '', '', '', '', '', '', '', '', '',
           '', false, '[]'::jsonb, '[]'::jsonb, '', now()
         FROM jsonb_array_elements($1) AS r",
    )
    .bind(Json(json!(rows)))
    .execute()?;
    Ok(())
}
