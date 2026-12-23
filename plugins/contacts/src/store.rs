use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::mirror::{Origin, ids_json};
use crate::record::Record;
use crate::tables::{Card, CardText, Change, NewCard, NewCardText, NewChange};

const MOST_DATA: usize = 400 * 1024;
const MOST_READ: i64 = 400 * 1024;
const ROWS: usize = 200;

pub struct Old {
    pub id: Id,
    pub uid: String,
    pub etag: String,
    pub name: String,
    pub photo: Option<Id>,
    pub data: String,
}

pub fn etags(mirror: Id, uids: &[&str]) -> Result<BTreeMap<String, (Id, String)>> {
    if uids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let rows: Vec<(Id, String, String)> = statement(
        "SELECT id, uid, etag FROM card
         WHERE mirror = $1 AND uid = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))",
    )
    .bind(mirror)
    .bind(Json(json!(uids)))
    .rows()?;
    let pairs = rows.into_iter().map(|(id, uid, etag)| (uid, (id, etag)));
    Ok(pairs.collect())
}

fn in_portions(sizes: Vec<(Id, i64)>) -> Vec<Vec<Id>> {
    let mut portions: Vec<Vec<Id>> = Vec::new();
    let mut filled = MOST_READ;
    for (id, size) in sizes {
        let size = size + 400;
        if filled + size > MOST_READ {
            portions.push(Vec::new());
            filled = 0;
        }
        filled += size;
        if let Some(last) = portions.last_mut() {
            last.push(id);
        }
    }
    portions
}

pub fn read(ids: &[Id]) -> Result<Vec<Old>> {
    let sizes: Vec<(Id, i64)> = statement(
        "SELECT card, octet_length(data)::bigint FROM card_text
         WHERE card = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1))) ORDER BY card",
    )
    .bind(ids_json(ids))
    .rows()?;
    let mut found = Vec::new();
    for portion in in_portions(sizes) {
        let rows: Vec<(Id, String, String, String, Option<Id>, String)> = statement(
            "SELECT c.id, c.uid, c.etag, c.name, c.photo, t.data
             FROM card c JOIN card_text t ON t.card = c.id
             WHERE c.id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1))) ORDER BY c.id",
        )
        .bind(ids_json(&portion))
        .rows()?;
        found.extend(
            rows.into_iter()
                .map(|(id, uid, etag, name, photo, data)| Old {
                    id,
                    uid,
                    etag,
                    name,
                    photo,
                    data,
                }),
        );
    }
    Ok(found)
}

pub fn left_over(mirror: Id, round: i32) -> Result<Vec<String>> {
    let rows: Vec<(String,)> = statement("SELECT uid FROM card WHERE mirror = $1 AND round < $2")
        .bind(mirror)
        .bind(round)
        .rows()?;
    Ok(rows.into_iter().map(|(uid,)| uid).collect())
}

pub fn keep(mirror: Id, uids: &[String], round: i32) -> Result<()> {
    statement(
        "UPDATE card SET round = $3
         WHERE mirror = $1 AND uid = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))",
    )
    .bind(mirror)
    .bind(Json(json!(uids)))
    .bind(round)
    .execute()?;
    Ok(())
}

fn note(origin: &Origin<'_>, kind: &str, mirror: Id, old: Option<Old>, new: Seen) -> NewChange {
    let key = (origin.collection.to_owned(), new.uid.clone());
    let expected = (kind != "removed").then(|| new.etag.clone());
    let cause = origin
        .cause
        .filter(|cause| cause.written.get(&key) == Some(&expected));
    let (before, before_etag, photo) = match old {
        Some(old) => (Some(old.data), old.etag, old.photo),
        None => (None, String::new(), None),
    };
    NewChange {
        mirror,
        uid: new.uid,
        name: new.name,
        kind: kind.to_owned(),
        before,
        before_etag,
        photo,
        etag: new.etag,
        step: cause.map(|cause| cause.step.clone()).unwrap_or_default(),
        action: cause.map(|cause| cause.action.clone()).unwrap_or_default(),
        person: cause.map(|cause| cause.person.clone()).unwrap_or_default(),
        at: origin.at,
        undone: false,
    }
}

struct Seen {
    uid: String,
    name: String,
    etag: String,
}

pub fn remove(mirror: Id, uids: &[String], origin: Option<&Origin<'_>>) -> Result<()> {
    for uids in uids.chunks(ROWS) {
        let uids: Vec<&str> = uids.iter().map(String::as_str).collect();
        let ids: Vec<Id> = etags(mirror, &uids)?
            .into_values()
            .map(|one| one.0)
            .collect();
        if ids.is_empty() {
            continue;
        }
        if let Some(origin) = origin {
            let notes = read(&ids)?.into_iter().map(|old| {
                let seen = Seen {
                    uid: old.uid.clone(),
                    name: old.name.clone(),
                    etag: String::new(),
                };
                note(origin, "removed", mirror, Some(old), seen)
            });
            Change::insert_all(notes.collect::<Vec<_>>())?;
        }
        statement(
            "DELETE FROM card WHERE id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))",
        )
        .bind(ids_json(&ids))
        .execute()?;
    }
    Ok(())
}

fn fitting(data: String) -> String {
    if data.len() > MOST_DATA {
        String::new()
    } else {
        data
    }
}

pub fn add(records: Vec<Record>, origin: Option<&Origin<'_>>) -> Result<()> {
    if records.is_empty() {
        return Ok(());
    }
    if let Some(origin) = origin {
        let notes = records.iter().map(|one| {
            let seen = Seen {
                uid: one.card.uid.clone(),
                name: one.card.name.clone(),
                etag: one.card.etag.clone(),
            };
            note(origin, "created", one.card.mirror, None, seen)
        });
        Change::insert_all(notes.collect::<Vec<_>>())?;
    }
    let (cards, texts): (Vec<NewCard>, Vec<String>) = records
        .into_iter()
        .map(|one| (one.card, fitting(one.data)))
        .unzip();
    let made = Card::insert_all(cards)?;
    let texts = made.iter().zip(texts).map(|(card, data)| NewCardText {
        card: card.id,
        data,
    });
    CardText::insert_all(texts.collect::<Vec<_>>())?;
    index(&made.iter().map(|card| card.id).collect::<Vec<_>>())
}

fn index(cards: &[Id]) -> Result<()> {
    for text in [
        "DELETE FROM card_key k WHERE card = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
           AND NOT EXISTS (SELECT 1 FROM card c, jsonb_array_elements_text(c.keys) n
             WHERE c.id = k.card AND n.value = k.key
               AND c.id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1))))",
        "INSERT INTO card_key (mirror, card, key)
         SELECT c.mirror, c.id, n.value FROM card c, jsonb_array_elements_text(c.keys) n
         WHERE c.id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
           AND NOT EXISTS (SELECT 1 FROM card_key k WHERE k.card = c.id AND k.key = n.value
             AND k.card = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1))))",
    ] {
        statement(text).bind(ids_json(cards)).execute()?;
    }
    Ok(())
}

fn says_the_same(old: &str, new: &str) -> bool {
    let words = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|line| !line.starts_with("REV") && !line.starts_with("PRODID"))
            .map(str::to_owned)
            .collect()
    };
    words(old) == words(new)
}

pub fn change(records: Vec<(Id, Record)>, origin: Option<&Origin<'_>>) -> Result<()> {
    let mut records = records.into_iter().peekable();
    while records.peek().is_some() {
        let some: Vec<(Id, Record)> = records.by_ref().take(ROWS).collect();
        if let Some(origin) = origin {
            let ids: Vec<Id> = some.iter().map(|(id, _)| *id).collect();
            let mut old: BTreeMap<Id, Old> =
                read(&ids)?.into_iter().map(|old| (old.id, old)).collect();
            let notes = some.iter().filter_map(|(id, new)| {
                let old = old.remove(id)?;
                let is_same = old.photo == new.card.photo && says_the_same(&old.data, &new.data);
                let seen = Seen {
                    uid: old.uid.clone(),
                    name: new.card.name.clone(),
                    etag: new.card.etag.clone(),
                };
                (!is_same).then(|| note(origin, "changed", new.card.mirror, Some(old), seen))
            });
            Change::insert_all(notes.collect::<Vec<_>>())?;
        }
        update(some)?;
    }
    Ok(())
}

fn row(id: Id, card: &NewCard) -> Value {
    json!({
        "id": id, "etag": card.etag, "round": card.round, "name": card.name,
        "first": card.first, "last": card.last,
        "letter_first": card.letter_first, "letter_last": card.letter_last,
        "company": card.company, "department": card.department, "job": card.job,
        "email": card.email, "phone": card.phone, "city": card.city,
        "starred": card.starred, "photo": card.photo,
        "birthday": card.birthday, "birth_year": card.birth_year,
        "labels": card.labels.0, "keys": card.keys.0,
        "haystack": card.haystack, "updated_at": card.updated_at,
    })
}

const UPDATE: &str = "UPDATE card SET
    etag = r.value ->> 'etag', round = (r.value ->> 'round')::int, name = r.value ->> 'name',
    first = r.value ->> 'first', last = r.value ->> 'last',
    letter_first = r.value ->> 'letter_first', letter_last = r.value ->> 'letter_last',
    company = r.value ->> 'company', department = r.value ->> 'department', job = r.value ->> 'job',
    email = r.value ->> 'email', phone = r.value ->> 'phone', city = r.value ->> 'city',
    starred = (r.value ->> 'starred')::boolean, photo = (r.value ->> 'photo')::bigint,
    birthday = (r.value ->> 'birthday')::int, birth_year = (r.value ->> 'birth_year')::int,
    labels = r.value -> 'labels', keys = r.value -> 'keys',
    haystack = r.value ->> 'haystack', updated_at = (r.value ->> 'updated_at')::timestamptz
    FROM jsonb_array_elements($1) AS r WHERE card.id = (r.value ->> 'id')::bigint
      AND card.id = ANY(ARRAY(SELECT (value ->> 'id')::bigint FROM jsonb_array_elements($1)))";

fn update(records: Vec<(Id, Record)>) -> Result<()> {
    let rows: Vec<Value> = records
        .iter()
        .map(|(id, one)| row(*id, &one.card))
        .collect();
    statement(UPDATE).bind(Json(json!(rows))).execute()?;
    index(&records.iter().map(|(id, _)| *id).collect::<Vec<_>>())?;
    let mut portion: Vec<Value> = Vec::new();
    let mut filled = 0;
    for (id, one) in records {
        let data = fitting(one.data);
        filled += data.len();
        portion.push(json!({"id": id, "data": data}));
        if filled > MOST_DATA {
            write_texts(std::mem::take(&mut portion))?;
            filled = 0;
        }
    }
    write_texts(portion)
}

fn write_texts(rows: Vec<Value>) -> Result<()> {
    statement(
        "UPDATE card_text SET data = r.value ->> 'data'
         FROM jsonb_array_elements($1) AS r WHERE card = (r.value ->> 'id')::bigint
           AND card = ANY(ARRAY(SELECT (value ->> 'id')::bigint FROM jsonb_array_elements($1)))",
    )
    .bind(Json(json!(rows)))
    .execute()?;
    Ok(())
}
