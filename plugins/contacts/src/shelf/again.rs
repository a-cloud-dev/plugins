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
        "SELECT EXISTS (SELECT 1 FROM card c
             WHERE c.book = (w.value ->> 'book')::bigint AND c.uri = w.value ->> 'uri'),
           CASE WHEN NOT EXISTS (SELECT 1 FROM card c WHERE c.id = g.card) THEN g.card END,
           CASE WHEN NOT EXISTS (SELECT 1 FROM card c
             WHERE c.book = (w.value ->> 'book')::bigint AND c.uri = g.uri) THEN g.uri END
         FROM jsonb_array_elements($1) AS w
         LEFT JOIN LATERAL (SELECT o.card, o.uri FROM gone o
           WHERE o.book = (w.value ->> 'book')::bigint AND o.uid = w.value ->> 'uid'
             AND o.card IS NOT NULL ORDER BY o.turn DESC LIMIT 1) AS g ON true
         ORDER BY (w.value ->> 'at')::int",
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
