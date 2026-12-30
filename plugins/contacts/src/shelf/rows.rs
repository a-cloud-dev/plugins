use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};
use acloud::{Subject, live};
use sha2::{Digest, Sha256};

use crate::text::id_list;

pub(super) struct Kept {
    pub card: Option<Id>,
    pub etag: String,
    pub private: bool,
}

pub(super) struct Spot {
    pub card: Id,
    pub book: Id,
    pub turn: i64,
    pub etag: String,
}

impl Spot {
    pub fn gone(card: Id, book: Id, turn: i64) -> Self {
        Self {
            card,
            book,
            turn,
            etag: String::new(),
        }
    }
}

pub(super) fn etag(book: Id, turn: i64, uid: &str, now: Timestamp) -> String {
    let made = format!("{book} {turn} {} {uid}", now.unix_micros());
    let hash = Sha256::digest(made.as_bytes());
    hash.iter()
        .take(12)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub(super) fn lock(mut books: Vec<Id>) -> Result<BTreeMap<Id, (i64, i64)>> {
    books.sort_unstable();
    books.dedup();
    let rows: Vec<(Id, i64, i64)> = statement(
        "UPDATE address_book SET turn = turn
         WHERE id IN (SELECT id FROM address_book
           WHERE id = ANY(cast(cast($1 AS text) AS bigint[])) ORDER BY id FOR UPDATE)
         RETURNING id, turn, sheets",
    )
    .bind(id_list(&books))
    .rows()?;
    let turns = rows.into_iter();
    Ok(turns
        .map(|(id, turn, sheets)| (id, (turn, sheets)))
        .collect())
}

pub(super) fn kept(keys: &[(Id, String)]) -> Result<BTreeMap<(Id, String), Kept>> {
    let wanted: Vec<Value> = keys
        .iter()
        .map(|(book, uid)| json!({"book": book, "uid": uid}))
        .collect();
    let rows: Vec<(Id, Id, String, String, bool)> = statement(
        "SELECT s.id, s.book, s.uid, s.etag, s.private
         FROM jsonb_array_elements($1) AS w
         JOIN card s ON s.book = (w.value ->> 'book')::bigint AND s.uid = w.value ->> 'uid'",
    )
    .bind(Json(json!(wanted)))
    .rows()?;
    let found = rows.into_iter().map(|(card, book, uid, etag, private)| {
        let kept = Kept {
            card: Some(card),
            etag,
            private,
        };
        ((book, uid), kept)
    });
    Ok(found.collect())
}

fn spots(all: &[Spot]) -> Json<Value> {
    let rows = all.iter().map(
        |spot| json!({"id": spot.card, "book": spot.book, "turn": spot.turn, "etag": spot.etag}),
    );
    Json(rows.collect())
}

pub(super) fn trace(gone: &[Spot]) -> Result<()> {
    if gone.is_empty() {
        return Ok(());
    }
    statement(
        "INSERT INTO gone (book, uri, uid, card, private, turn, at)
         SELECT s.book, s.uri, s.uid, s.id, s.private, (r.value ->> 'turn')::bigint, now()
         FROM jsonb_array_elements($1) AS r JOIN card s ON s.id = (r.value ->> 'id')::bigint",
    )
    .bind(spots(gone))
    .execute()?;
    Ok(())
}

pub(super) fn open(cards: &[Id]) -> Result<Vec<(Id, Id)>> {
    if cards.is_empty() {
        return Ok(Vec::new());
    }
    statement(
        "SELECT id, book FROM card
         WHERE id = ANY(cast(cast($1 AS text) AS bigint[])) AND NOT private ORDER BY id",
    )
    .bind(id_list(cards))
    .rows()
}

pub(super) fn delete(gone: &[Spot]) -> Result<()> {
    let ids: Vec<Id> = gone.iter().map(|spot| spot.card).collect();
    if ids.is_empty() {
        return Ok(());
    }
    statement("DELETE FROM card WHERE id = ANY(cast(cast($1 AS text) AS bigint[]))")
        .bind(id_list(&ids))
        .execute()?;
    Ok(())
}

pub(super) fn relocate(moved: &[Spot]) -> Result<()> {
    if moved.is_empty() {
        return Ok(());
    }
    statement(
        "UPDATE card SET book = (r.value ->> 'book')::bigint,
           scope = (r.value ->> 'book')::bigint
             * CASE WHEN card.scope > 0 THEN 1 WHEN card.scope < 0 THEN -1 ELSE 0 END,
           etag = r.value ->> 'etag',
           turn = (r.value ->> 'turn')::bigint, changed_at = now(),
           uri = CASE WHEN EXISTS (SELECT 1 FROM card o
               WHERE o.book = (r.value ->> 'book')::bigint AND o.uri = card.uri)
             THEN (r.value ->> 'etag') || '.vcf' ELSE card.uri END
         FROM jsonb_array_elements($1) AS r WHERE card.id = (r.value ->> 'id')::bigint",
    )
    .bind(spots(moved))
    .execute()?;
    Ok(())
}

pub(super) fn index(cards: &[Id]) -> Result<()> {
    if cards.is_empty() {
        return Ok(());
    }
    for text in [
        "DELETE FROM card_key k WHERE card = ANY(cast(cast($1 AS text) AS bigint[]))
           AND NOT EXISTS (SELECT 1 FROM card c, jsonb_array_elements_text(c.keys) n
             WHERE c.id = k.card AND c.scope = k.scope AND n.value = k.key
               AND c.id = ANY(cast(cast($1 AS text) AS bigint[])))",
        "INSERT INTO card_key (scope, card, key)
         SELECT c.scope, c.id, n.value FROM card c, jsonb_array_elements_text(c.keys) n
         WHERE c.id = ANY(cast(cast($1 AS text) AS bigint[]))
           AND NOT EXISTS (SELECT 1 FROM card_key k WHERE k.card = c.id AND k.key = n.value
             AND k.card = ANY(cast(cast($1 AS text) AS bigint[])))",
        "UPDATE card_key k SET twin = true
         FROM (SELECT DISTINCT key FROM card_key
           WHERE card = ANY(cast(cast($1 AS text) AS bigint[]))) n
         WHERE k.key = n.key AND NOT k.twin
           AND EXISTS (SELECT 1 FROM card_key o WHERE o.key = k.key AND o.card <> k.card)",
    ] {
        statement(text).bind(id_list(cards)).execute()?;
    }
    Ok(())
}

pub(super) fn advance(turns: &BTreeMap<Id, (i64, i64)>) -> Result<()> {
    let rows: Vec<Value> = turns
        .iter()
        .map(|(id, (turn, sheets))| json!({"id": id, "turn": turn, "sheets": sheets}))
        .collect();
    statement(
        "UPDATE address_book SET turn = (r.value ->> 'turn')::bigint,
           sheets = (r.value ->> 'sheets')::bigint
         FROM jsonb_array_elements($1) AS r WHERE address_book.id = (r.value ->> 'id')::bigint",
    )
    .bind(Json(json!(rows)))
    .execute()?;
    let books = turns.keys().map(|id| super::subject(*id));
    live::changed_all(&books.collect::<Vec<Subject>>())
}
