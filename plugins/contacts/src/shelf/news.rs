use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use super::turns::Place;
use super::{Entry, Right, Shelf};
use crate::mirror::id_list;

const MOST_BYTES: i64 = 400 * 1024;
const PIECE: i64 = 100 * 1024;

pub struct News {
    pub changed: Vec<Entry>,
    pub removed: Vec<String>,
    pub token: String,
    pub more: bool,
}

struct Head {
    sheet: Option<Id>,
    uid: String,
    etag: String,
    private: bool,
    size: i64,
    turn: i64,
}

type Row = (Option<Id>, String, String, bool, i64, i64);

fn unknown() -> Error {
    Error::invalid("this place in the changes is not known any more")
}

fn heads(shelf: &Shelf, place: Place, last: i64, limit: u32) -> Result<Vec<Head>> {
    let rows: Vec<Row> = statement(
        "SELECT sheet, uid, etag, private, size, turn FROM (
           (SELECT id AS sheet, uid, etag, private, size::bigint AS size, turn FROM sheet
            WHERE book = $1 AND turn > $2 AND turn <= $3 ORDER BY turn LIMIT $4)
           UNION ALL
           (SELECT NULL::bigint, g.uid, '', false, 0::bigint, g.turn FROM gone g
            WHERE g.book = $1 AND g.turn > $5 AND g.turn <= $3
              AND NOT EXISTS (SELECT 1 FROM sheet s WHERE s.book = g.book AND s.uid = g.uid)
            ORDER BY g.turn LIMIT $4)) AS heads
         ORDER BY turn LIMIT $4",
    )
    .bind(shelf.key)
    .bind(place.turn)
    .bind(last)
    .bind(i64::from(limit) + 1)
    .bind(place.gone_after())
    .rows()?;
    let heads = rows
        .into_iter()
        .map(|(sheet, uid, etag, private, size, turn)| Head {
            sheet,
            uid,
            etag,
            private,
            size,
            turn,
        });
    Ok(heads.collect())
}

fn large(id: Id, size: i64) -> Result<String> {
    let mut text = String::new();
    let mut from: i64 = 1;
    while i64::try_from(text.len()).is_ok_and(|held| held < size) {
        let piece: Option<(String,)> =
            statement("SELECT substr(data, $2::int, $3::int) FROM sheet WHERE id = $1")
                .bind(id)
                .bind(from)
                .bind(PIECE)
                .one()?;
        match piece {
            Some((piece,)) if !piece.is_empty() => text.push_str(&piece),
            _ => break,
        }
        from += PIECE;
    }
    Ok(text)
}

pub(super) fn texts(sizes: &[(Id, i64)]) -> Result<BTreeMap<Id, String>> {
    let mut found = BTreeMap::new();
    let mut portion = Vec::new();
    let mut filled = 0;
    for (id, size) in sizes {
        if *size > MOST_BYTES {
            found.insert(*id, large(*id, *size)?);
            continue;
        }
        if filled + size > MOST_BYTES {
            found.extend(read(&std::mem::take(&mut portion))?);
            filled = 0;
        }
        filled += size;
        portion.push(*id);
    }
    found.extend(read(&portion)?);
    Ok(found)
}

fn read(ids: &[Id]) -> Result<Vec<(Id, String)>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    statement("SELECT id, data FROM sheet WHERE id = ANY(cast(cast($1 AS text) AS bigint[]))")
        .bind(id_list(ids))
        .rows()
}

pub fn news(shelf: &Shelf, token: Option<&str>, limit: u32) -> Result<News> {
    let row: Option<(i64, i64)> = statement("SELECT turn, floor FROM address_book WHERE id = $1")
        .bind(shelf.key)
        .one()?;
    let (last, floor) = row.ok_or_else(Error::not_found)?;
    let place = match token {
        Some(token) => Place::parse(token).ok_or_else(unknown)?,
        None => Place::first(last),
    };
    if !place.is_known(last, floor) {
        return Err(unknown());
    }
    let mut heads = heads(shelf, place, last, limit)?;
    let most = usize::try_from(limit).unwrap_or(usize::MAX);
    let more = heads.len() > most;
    heads.truncate(most);
    let reached = heads.last().filter(|_| more).map_or(last, |head| head.turn);
    let is_open = |head: &Head| shelf.right == Right::Owner || !head.private;
    let sizes: Vec<(Id, i64)> = heads
        .iter()
        .filter(|head| is_open(head))
        .filter_map(|head| Some((head.sheet?, head.size)))
        .collect();
    let mut texts = texts(&sizes)?;
    let (mut changed, mut removed) = (Vec::new(), Vec::new());
    for head in heads {
        match head.sheet.and_then(|id| texts.remove(&id)) {
            Some(data) => changed.push(Entry {
                uid: head.uid,
                etag: head.etag,
                data,
            }),
            None => removed.push(head.uid),
        }
    }
    Ok(News {
        changed,
        removed,
        token: place.at(reached).to_string(),
        more,
    })
}
