use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::again;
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
    let (added, mut changed): (Vec<_>, Vec<_>) =
        all.into_iter().partition(|one| one.card.is_none());
    let (added, returned) = placed(added)?;
    let mut put: Vec<Id> = returned.iter().filter_map(|one| one.card).collect();
    changed.extend(returned);
    let (mut rows, mut data) = (Vec::new(), Vec::new());
    for mut new in added {
        if !is_small {
            data.push(std::mem::take(&mut new.data));
        }
        rows.push(new);
    }
    let made: Vec<Id> = Card::insert_all(rows)?.iter().map(|card| card.id).collect();
    let mut texts: Vec<(Id, String)> = made.iter().copied().zip(data).collect();
    rewrite(changed, is_small, &mut texts)?;
    fill(texts)?;
    put.extend(made);
    Ok(put)
}

fn placed(added: Vec<Wanted>) -> Result<(Vec<NewCard>, Vec<Wanted>)> {
    let asked = added.iter();
    let asked: Vec<_> = asked
        .map(|one| (one.new.book, one.new.uid.as_str(), name(&one.new.uid)))
        .collect();
    let before = again::before(&asked)?;
    let (mut fresh, mut returned) = (Vec::new(), Vec::new());
    for (mut one, before) in added.into_iter().zip(before) {
        let free = name(&one.new.uid).filter(|_| !before.is_taken);
        let uri = one.uri.take().or(before.uri).or(free);
        one.new.uri = uri.unwrap_or_else(|| format!("{}.vcf", one.new.etag));
        one.card = before.card;
        if one.card.is_some() {
            returned.push(one);
        } else {
            fresh.push(one.new);
        }
    }
    let places = returned.iter().filter_map(|one| {
        Some(again::Return {
            card: one.card?,
            book: one.new.book,
            uri: &one.new.uri,
            uid: &one.new.uid,
        })
    });
    again::hold(&places.collect::<Vec<_>>())?;
    Ok((fresh, returned))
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
