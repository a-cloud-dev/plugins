use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::mirror::id_list;
use crate::tables::{NewSheet as Row, Sheet};

const MOST_NAME: usize = 200;
const MOST_TOGETHER: usize = 400 * 1024;

pub(super) struct Kept {
    pub sheet: Option<Id>,
    pub etag: String,
    pub private: bool,
}

pub(super) struct Spot {
    pub sheet: Id,
    pub book: Id,
    pub turn: i64,
    pub etag: String,
}

pub(super) struct NewSheet {
    pub sheet: Option<Id>,
    pub book: Id,
    pub uri: Option<String>,
    pub uid: String,
    pub etag: String,
    pub private: bool,
    pub data: String,
    pub turn: i64,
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
         JOIN sheet s ON s.book = (w.value ->> 'book')::bigint AND s.uid = w.value ->> 'uid'",
    )
    .bind(Json(json!(wanted)))
    .rows()?;
    let found = rows.into_iter().map(|(sheet, book, uid, etag, private)| {
        let kept = Kept {
            sheet: Some(sheet),
            etag,
            private,
        };
        ((book, uid), kept)
    });
    Ok(found.collect())
}

fn spots(all: &[Spot]) -> Json<Value> {
    let rows = all.iter().map(
        |spot| json!({"id": spot.sheet, "book": spot.book, "turn": spot.turn, "etag": spot.etag}),
    );
    Json(rows.collect())
}

pub(super) fn trace(gone: &[Spot]) -> Result<()> {
    if gone.is_empty() {
        return Ok(());
    }
    statement(
        "INSERT INTO gone (book, uri, uid, turn, at)
         SELECT s.book, s.uri, s.uid, (r.value ->> 'turn')::bigint, now()
         FROM jsonb_array_elements($1) AS r JOIN sheet s ON s.id = (r.value ->> 'id')::bigint",
    )
    .bind(spots(gone))
    .execute()?;
    Ok(())
}

pub(super) fn delete(gone: &[Spot], but: &[Id]) -> Result<()> {
    let ids: Vec<Id> = gone.iter().map(|spot| spot.sheet).collect();
    let ids: Vec<Id> = ids.into_iter().filter(|id| !but.contains(id)).collect();
    if ids.is_empty() {
        return Ok(());
    }
    statement("DELETE FROM sheet WHERE id = ANY(cast(cast($1 AS text) AS bigint[]))")
        .bind(id_list(&ids))
        .execute()?;
    Ok(())
}

pub(super) fn relocate(moved: &[Spot]) -> Result<()> {
    if moved.is_empty() {
        return Ok(());
    }
    statement(
        "UPDATE sheet SET book = (r.value ->> 'book')::bigint, etag = r.value ->> 'etag',
           turn = (r.value ->> 'turn')::bigint, changed_at = now(),
           uri = CASE WHEN EXISTS (SELECT 1 FROM sheet o
               WHERE o.book = (r.value ->> 'book')::bigint AND o.uri = sheet.uri)
             THEN (r.value ->> 'etag') || '.vcf' ELSE sheet.uri END
         FROM jsonb_array_elements($1) AS r WHERE sheet.id = (r.value ->> 'id')::bigint",
    )
    .bind(spots(moved))
    .execute()?;
    Ok(())
}

pub(super) fn put(all: Vec<NewSheet>, now: Timestamp) -> Result<()> {
    let (added, changed): (Vec<_>, Vec<_>) = all.into_iter().partition(|one| one.sheet.is_none());
    let mut texts = Vec::new();
    let taken = taken(&added)?;
    let mut rows = Vec::new();
    let mut data = Vec::new();
    for one in added {
        let wanted = name(&one.uid);
        let is_free = |uri: &String| !taken.contains(&(one.book, uri.clone()));
        rows.push(Row {
            book: one.book,
            uri: one
                .uri
                .or(wanted.filter(is_free))
                .unwrap_or(format!("{}.vcf", one.etag)),
            uid: one.uid,
            etag: one.etag,
            private: one.private,
            size: length(&one.data)?,
            data: String::new(),
            turn: one.turn,
            changed_at: now,
        });
        data.push(one.data);
    }
    let made = Sheet::insert_all(rows)?;
    texts.extend(made.iter().map(|sheet| sheet.id).zip(data));
    rewrite(changed, &mut texts)?;
    fill(texts)
}

fn length(data: &str) -> Result<i32> {
    i32::try_from(data.len()).map_err(|_| Error::invalid("this contact is too large"))
}

fn name(uid: &str) -> Option<String> {
    let is_plain = !uid.is_empty()
        && uid.len() <= MOST_NAME
        && !uid.starts_with('.')
        && !uid
            .chars()
            .any(|one| one.is_control() || "/\\".contains(one));
    is_plain.then(|| format!("{uid}.vcf"))
}

fn taken(added: &[NewSheet]) -> Result<BTreeSet<(Id, String)>> {
    let wanted: Vec<Value> = added
        .iter()
        .filter_map(|one| Some(json!({"book": one.book, "uri": name(&one.uid)?})))
        .collect();
    if wanted.is_empty() {
        return Ok(BTreeSet::new());
    }
    let rows: Vec<(Id, String)> = statement(
        "SELECT s.book, s.uri FROM jsonb_array_elements($1) AS w
         JOIN sheet s ON s.book = (w.value ->> 'book')::bigint AND s.uri = w.value ->> 'uri'",
    )
    .bind(Json(json!(wanted)))
    .rows()?;
    Ok(rows.into_iter().collect())
}

fn rewrite(changed: Vec<NewSheet>, texts: &mut Vec<(Id, String)>) -> Result<()> {
    let mut rows = Vec::new();
    for one in changed {
        let Some(sheet) = one.sheet else { continue };
        rows.push(json!({
            "id": sheet, "uid": one.uid, "etag": one.etag, "private": one.private,
            "size": length(&one.data)?, "turn": one.turn,
        }));
        texts.push((sheet, one.data));
    }
    if rows.is_empty() {
        return Ok(());
    }
    statement(
        "UPDATE sheet SET uid = r.value ->> 'uid', etag = r.value ->> 'etag',
           private = (r.value ->> 'private')::boolean,
           size = (r.value ->> 'size')::int, turn = (r.value ->> 'turn')::bigint,
           changed_at = now()
         FROM jsonb_array_elements($1) AS r WHERE sheet.id = (r.value ->> 'id')::bigint",
    )
    .bind(Json(json!(rows)))
    .execute()?;
    Ok(())
}

fn fill(texts: Vec<(Id, String)>) -> Result<()> {
    let mut portion = Vec::new();
    let mut filled = 0;
    for (id, data) in texts {
        if data.len() > MOST_TOGETHER {
            statement("UPDATE sheet SET data = $2 WHERE id = $1")
                .bind(id)
                .bind(data)
                .execute()?;
            continue;
        }
        if filled + data.len() > MOST_TOGETHER {
            write(std::mem::take(&mut portion))?;
            filled = 0;
        }
        filled += data.len();
        portion.push(json!({"id": id, "data": data}));
    }
    write(portion)
}

fn write(rows: Vec<Value>) -> Result<()> {
    if rows.is_empty() {
        return Ok(());
    }
    statement(
        "UPDATE sheet SET data = r.value ->> 'data'
         FROM jsonb_array_elements($1) AS r WHERE sheet.id = (r.value ->> 'id')::bigint",
    )
    .bind(Json(json!(rows)))
    .execute()?;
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
    Ok(())
}
