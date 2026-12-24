use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use super::Shelf;
use super::round::Head;
use crate::text::id_list;
use crate::vcard::{self, Node};

const MOST_BYTES: i64 = 400 * 1024;
const PIECE: i64 = 100 * 1024;

macro_rules! bare {
    () => {
        "left(data, picture_at) || substr(data, picture_at + picture_size + 1)"
    };
}

pub struct Held {
    pub id: Id,
    pub scope: i64,
    pub uid: String,
    pub etag: String,
    pub name: String,
    pub photo: Option<Id>,
    pub data: String,
}

impl Held {
    pub fn node(&self) -> Result<Node> {
        let mut node = vcard::parse(&self.data)
            .map_err(|_| Error::invalid("this contact is too large or damaged to change"))?;
        vcard::take_picture(&mut node);
        Ok(node)
    }
}

fn large(id: Id, size: i64) -> Result<String> {
    let mut text = String::new();
    let mut from: i64 = 1;
    while i64::try_from(text.len()).is_ok_and(|held| held < size) {
        let piece: Option<(String,)> =
            statement("SELECT substr(data, $2::int, $3::int) FROM card WHERE id = $1")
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

fn portions(sizes: &[(Id, i64)]) -> Vec<Vec<Id>> {
    let mut portions = Vec::new();
    let mut filled = MOST_BYTES;
    for (id, size) in sizes {
        if filled + size > MOST_BYTES {
            portions.push(Vec::new());
            filled = 0;
        }
        filled += size;
        if let Some(last) = portions.last_mut() {
            last.push(*id);
        }
    }
    portions
}

pub fn read(heads: Vec<Head>) -> Result<Vec<(Head, String)>> {
    let sizes: Vec<(Id, i64)> = heads.iter().map(|head| (head.card, head.size)).collect();
    let (small, big): (Vec<_>, Vec<_>) = sizes.into_iter().partition(|one| one.1 <= MOST_BYTES);
    let mut texts = BTreeMap::new();
    for (id, size) in big {
        texts.insert(id, large(id, size)?);
    }
    for ids in portions(&small) {
        let rows: Vec<(Id, String)> = statement(
            "SELECT id, data FROM card WHERE id = ANY(cast(cast($1 AS text) AS bigint[]))",
        )
        .bind(id_list(&ids))
        .rows()?;
        texts.extend(rows);
    }
    let known = heads.into_iter();
    Ok(known
        .filter_map(|head| Some((texts.remove(&head.card)?, head)))
        .map(|(text, head)| (head, text))
        .collect())
}

pub fn held(ids: &[Id]) -> Result<Vec<Held>> {
    type Row = (Id, i64, String, String, String, Option<Id>, i64);
    let mut found = Vec::new();
    for ids in ids.chunks(1_000) {
        let rows: Vec<Row> = statement(
            "SELECT id, scope, uid, etag, name, photo, (size - picture_size)::bigint FROM card
             WHERE id = ANY(cast(cast($1 AS text) AS bigint[])) ORDER BY id",
        )
        .bind(id_list(ids))
        .rows()?;
        let sizes: Vec<(Id, i64)> = rows.iter().map(|row| (row.0, row.6)).collect();
        let mut texts = bare(&sizes)?;
        found.extend(rows.into_iter().map(|row| Held {
            id: row.0,
            scope: row.1,
            uid: row.2,
            etag: row.3,
            name: row.4,
            photo: row.5,
            data: texts.remove(&row.0).unwrap_or_default(),
        }));
    }
    Ok(found)
}

fn bare(sizes: &[(Id, i64)]) -> Result<BTreeMap<Id, String>> {
    let small: Vec<(Id, i64)> = sizes
        .iter()
        .copied()
        .filter(|one| one.1 <= MOST_BYTES)
        .collect();
    let mut texts = BTreeMap::new();
    for ids in portions(&small) {
        let rows: Vec<(Id, String)> = statement(concat!(
            "SELECT id, ",
            bare!(),
            " FROM card WHERE id = ANY(cast(cast($1 AS text) AS bigint[]))"
        ))
        .bind(id_list(&ids))
        .rows()?;
        texts.extend(rows);
    }
    Ok(texts)
}

pub fn ids(shelf: &Shelf, uids: &[&str]) -> Result<BTreeMap<String, Id>> {
    let rows: Vec<(String, Id)> = statement(
        "SELECT uid, id FROM card
         WHERE book = $1 AND uid = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))",
    )
    .bind(shelf.key)
    .bind(Json(acloud::serde_json::json!(uids)))
    .rows()?;
    Ok(rows.into_iter().collect())
}
