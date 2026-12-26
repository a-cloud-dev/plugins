use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::tables::{Card, NewCard};

const MOST_NAME: usize = 200;
const MOST_TOGETHER: usize = 400 * 1024;

pub(super) struct Wanted {
    pub card: Option<Id>,
    pub uri: Option<String>,
    pub new: NewCard,
}

pub(super) fn bare(card: &NewCard) -> String {
    let number = |count: i32| usize::try_from(count).unwrap_or_default();
    let (at, size) = (number(card.picture_at), number(card.picture_size));
    if size == 0 {
        return card.data.clone();
    }
    let chars = card.data.chars();
    chars
        .clone()
        .take(at)
        .chain(chars.skip(at + size))
        .collect()
}

pub(super) fn put(all: Vec<Wanted>) -> Result<Vec<Id>> {
    let whole: usize = all.iter().map(|one| one.new.data.len()).sum();
    let is_small = whole <= MOST_TOGETHER;
    let (added, changed): (Vec<_>, Vec<_>) = all.into_iter().partition(|one| one.card.is_none());
    let taken = taken(&added)?;
    let (mut rows, mut data) = (Vec::new(), Vec::new());
    for mut one in added {
        let free = name(&one.new.uid).filter(|uri| !taken.contains(&(one.new.book, uri.clone())));
        one.new.uri = one.uri.or(free).unwrap_or(format!("{}.vcf", one.new.etag));
        if !is_small {
            data.push(std::mem::take(&mut one.new.data));
        }
        rows.push(one.new);
    }
    let made: Vec<Id> = Card::insert_all(rows)?.iter().map(|card| card.id).collect();
    let mut texts: Vec<(Id, String)> = made.iter().copied().zip(data).collect();
    rewrite(changed, is_small, &mut texts)?;
    fill(texts)?;
    Ok(made)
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

fn taken(added: &[Wanted]) -> Result<BTreeSet<(Id, String)>> {
    let wanted: Vec<Value> = added
        .iter()
        .filter_map(|one| Some(json!({"book": one.new.book, "uri": name(&one.new.uid)?})))
        .collect();
    if wanted.is_empty() {
        return Ok(BTreeSet::new());
    }
    let rows: Vec<(Id, String)> = statement(
        "SELECT s.book, s.uri FROM jsonb_array_elements($1) AS w
         JOIN card s ON s.book = (w.value ->> 'book')::bigint AND s.uri = w.value ->> 'uri'",
    )
    .bind(Json(json!(wanted)))
    .rows()?;
    Ok(rows.into_iter().collect())
}

fn row(id: Id, card: &NewCard, data: Option<&str>) -> Value {
    json!({
        "id": id, "scope": card.scope, "uid": card.uid, "etag": card.etag, "turn": card.turn,
        "private": card.private, "size": card.size, "data": data,
        "picture_at": card.picture_at, "picture_size": card.picture_size,
        "name": card.name, "first": card.first, "last": card.last,
        "letter_first": card.letter_first, "letter_last": card.letter_last,
        "company": card.company, "department": card.department, "job": card.job,
        "email": card.email, "phone": card.phone, "city": card.city,
        "starred": card.starred, "photo": card.photo,
        "birthday": card.birthday, "birth_year": card.birth_year,
        "labels": card.labels.0, "keys": card.keys.0, "haystack": card.haystack,
    })
}

const UPDATE: &str = "UPDATE card SET
    scope = (r.value ->> 'scope')::bigint, uid = r.value ->> 'uid',
    etag = r.value ->> 'etag', turn = (r.value ->> 'turn')::bigint,
    private = (r.value ->> 'private')::boolean, size = (r.value ->> 'size')::int,
    data = coalesce(r.value ->> 'data', card.data),
    picture_at = (r.value ->> 'picture_at')::int,
    picture_size = (r.value ->> 'picture_size')::int, name = r.value ->> 'name',
    first = r.value ->> 'first', last = r.value ->> 'last',
    letter_first = r.value ->> 'letter_first', letter_last = r.value ->> 'letter_last',
    company = r.value ->> 'company', department = r.value ->> 'department', job = r.value ->> 'job',
    email = r.value ->> 'email', phone = r.value ->> 'phone', city = r.value ->> 'city',
    starred = (r.value ->> 'starred')::boolean, photo = (r.value ->> 'photo')::bigint,
    birthday = (r.value ->> 'birthday')::int, birth_year = (r.value ->> 'birth_year')::int,
    labels = r.value -> 'labels', keys = r.value -> 'keys',
    haystack = r.value ->> 'haystack', changed_at = now()
    FROM jsonb_array_elements($1) AS r WHERE card.id = (r.value ->> 'id')::bigint
      AND card.id = ANY(ARRAY(SELECT (value ->> 'id')::bigint FROM jsonb_array_elements($1)))";

fn rewrite(changed: Vec<Wanted>, is_small: bool, texts: &mut Vec<(Id, String)>) -> Result<()> {
    let mut rows = Vec::new();
    for one in changed {
        let Some(card) = one.card else { continue };
        rows.push(row(card, &one.new, is_small.then_some(&one.new.data)));
        if !is_small {
            texts.push((card, one.new.data));
        }
    }
    if rows.is_empty() {
        return Ok(());
    }
    statement(UPDATE).bind(Json(json!(rows))).execute()?;
    Ok(())
}

fn fill(texts: Vec<(Id, String)>) -> Result<()> {
    let mut portion = Vec::new();
    let mut filled = 0;
    for (id, data) in texts {
        if data.len() > MOST_TOGETHER {
            statement("UPDATE card SET data = $2 WHERE id = $1")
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
        "UPDATE card SET data = r.value ->> 'data'
         FROM jsonb_array_elements($1) AS r WHERE card.id = (r.value ->> 'id')::bigint",
    )
    .bind(Json(json!(rows)))
    .execute()?;
    Ok(())
}
