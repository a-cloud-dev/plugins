use std::time::Duration;

use acloud::db::{save, statement};
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::budget::Budget;
use crate::finding;
use crate::jobs::work::RENEW;
use crate::record;
use crate::shelf;
use crate::vcard;

pub const RENEWED: i64 = i64::MAX;
const TAKE_NEXT: &str = "UPDATE address_book SET stalled = stalled + 1
    WHERE id = (SELECT id FROM address_book WHERE noted < $1 ORDER BY stalled, id LIMIT 1)
    RETURNING id, noted";
const AT_ONCE: i64 = 100;
const WORK_FOR: Duration = Duration::from_secs(2);
const CARDS_A_STEP: usize = 500;

fn next_ids(book: Id, after: i64) -> Result<Vec<Id>> {
    let rows: Vec<(Id,)> =
        statement("SELECT id FROM card WHERE book = $1 AND id > $2 ORDER BY id LIMIT $3")
            .bind(book)
            .bind(after)
            .bind(AT_ONCE)
            .rows()?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

fn reword(ids: &[Id]) -> Result<usize> {
    let held = shelf::held(ids)?;
    let bytes = held.iter().map(|one| one.data.len()).sum();
    let rows = held.iter().filter_map(|one| {
        let words = record::haystack(&vcard::fields(&one.node().ok()?));
        Some(json!({"id": one.id, "etag": one.etag, "words": words}))
    });
    let rows: Vec<Value> = rows.collect();
    statement(
        "UPDATE card SET haystack = r.value ->> 'words' FROM jsonb_array_elements($1) AS r
         WHERE card.id = (r.value ->> 'id')::bigint AND card.etag = r.value ->> 'etag'",
    )
    .bind(Json(json!(rows)))
    .execute()?;
    finding::write(ids)?;
    Ok(bytes)
}

pub fn proceed() -> Result<()> {
    let mut budget = Budget::new(WORK_FOR, CARDS_A_STEP);
    while !budget.is_spent() {
        let book: Option<(Id, i64)> = statement(TAKE_NEXT).bind(RENEWED).one()?;
        let Some((book, after)) = book else {
            return Ok(());
        };
        save()?;
        let ids = next_ids(book, after)?;
        let bytes = if ids.is_empty() { 0 } else { reword(&ids)? };
        statement("UPDATE address_book SET noted = $2, stalled = 0 WHERE id = $1")
            .bind(book)
            .bind(ids.last().map_or(RENEWED, |last| last.get()))
            .execute()?;
        budget.spend(ids.len().max(1), bytes);
        save()?;
    }
    RENEW.enqueue(&())
}
