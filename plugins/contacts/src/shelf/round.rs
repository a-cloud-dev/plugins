use acloud::db::statement;
use acloud::prelude::*;

use super::turns::Place;
use super::{Right, Shelf};

#[derive(Clone, Copy)]
pub(super) enum By {
    Uid,
    Uri,
}

pub struct Head {
    pub(super) sheet: Id,
    pub uri: String,
    pub uid: String,
    pub etag: String,
    pub(super) private: bool,
    pub size: i64,
    pub changed: i64,
}

pub struct Round {
    pub heads: Vec<Head>,
    pub gone: Vec<String>,
    pub token: String,
    pub more: bool,
}

type Row = (Option<Id>, String, String, String, bool, i64, i64, i64);

macro_rules! sheets {
    ($rest:literal) => {
        concat!(
            "SELECT id AS sheet, uri, uid, etag, private, size::bigint AS size,
               extract(epoch FROM changed_at)::bigint AS changed, turn FROM sheet WHERE book = $1 ",
            $rest
        )
    };
}

macro_rules! since {
    ($name:literal) => {
        concat!(
            "SELECT * FROM ((",
            sheets!("AND turn > $2 AND turn <= $3 ORDER BY turn LIMIT $4"),
            ") UNION ALL
             (SELECT NULL::bigint, g.uri, g.uid, '', false, 0::bigint, 0::bigint, g.turn FROM gone g
              WHERE g.book = $1 AND g.turn > $5 AND g.turn <= $3
                AND NOT EXISTS (SELECT 1 FROM sheet s WHERE s.book = g.book AND s.",
            $name,
            " = g.",
            $name,
            ") ORDER BY g.turn LIMIT $4)) AS heads ORDER BY turn LIMIT $4"
        )
    };
}

fn rows(shelf: &Shelf, place: Place, last: i64, limit: u32, by: By) -> Result<Vec<Row>> {
    let wanted = match by {
        By::Uid => statement(since!("uid")),
        By::Uri => statement(since!("uri")),
    };
    wanted
        .bind(shelf.key)
        .bind(place.turn)
        .bind(last)
        .bind(i64::from(limit) + 1)
        .bind(place.gone_after())
        .rows()
}

pub(super) fn head(row: Row) -> Option<Head> {
    let (sheet, uri, uid, etag, private, size, changed, _) = row;
    Some(Head {
        sheet: sheet?,
        uri,
        uid,
        etag,
        private,
        size,
        changed,
    })
}

pub(super) fn round(
    shelf: &Shelf,
    token: Option<&str>,
    limit: u32,
    by: By,
) -> Result<Option<Round>> {
    let row: Option<(i64, i64)> = statement("SELECT turn, floor FROM address_book WHERE id = $1")
        .bind(shelf.key)
        .one()?;
    let (last, floor) = row.ok_or_else(Error::not_found)?;
    let place = match token {
        Some(token) => Place::parse(token),
        None => Some(Place::first(last)),
    };
    let Some(place) = place.filter(|place| place.is_known(last, floor)) else {
        return Ok(None);
    };
    let mut rows = rows(shelf, place, last, limit, by)?;
    let most = usize::try_from(limit).unwrap_or(usize::MAX);
    let more = rows.len() > most;
    rows.truncate(most);
    let reached = rows.last().filter(|_| more).map_or(last, |row| row.7);
    let is_fresh = place.turn == 0;
    let (mut heads, mut gone) = (Vec::new(), Vec::new());
    for row in rows {
        let name = match by {
            By::Uid => row.2.clone(),
            By::Uri => row.1.clone(),
        };
        let is_trace = row.0.is_none();
        match head(row).filter(|head| shelf.shows(head.private)) {
            Some(head) => heads.push(head),
            None if is_trace || !is_fresh => gone.push(name),
            None => {}
        }
    }
    Ok(Some(Round {
        heads,
        gone,
        token: place.at(reached).to_string(),
        more,
    }))
}

pub fn changes(shelf: &Shelf, token: Option<&str>, limit: u32) -> Result<Option<Round>> {
    round(shelf, token, limit, By::Uri)
}

pub fn named(shelf: &Shelf, uris: &[String]) -> Result<Vec<Head>> {
    let held = by_uri(shelf, uris)?.into_iter();
    Ok(held.filter(|head| shelf.shows(head.private)).collect())
}

pub(super) fn by_uri(shelf: &Shelf, uris: &[String]) -> Result<Vec<Head>> {
    let mut found = Vec::new();
    for some in uris.chunks(1_000) {
        let rows: Vec<Row> = statement(sheets!(
            "AND uri = ANY(ARRAY(SELECT jsonb_array_elements_text($2)))"
        ))
        .bind(shelf.key)
        .bind(Json(some.to_vec()))
        .rows()?;
        found.extend(rows.into_iter().filter_map(head));
    }
    Ok(found)
}

pub fn holding(shelf: &Shelf, term: &str, after: i64) -> Result<(Vec<Head>, Option<i64>)> {
    const LIMIT: usize = 500;
    let rows: Vec<Row> = statement(sheets!(
        "AND turn > $2
           AND ($3 = '' OR strpos(lower(
             replace(replace(replace(data, $4, ''), $5, ''), $6, '')), $3) > 0)
         ORDER BY turn LIMIT 500"
    ))
    .bind(shelf.key)
    .bind(after)
    .bind(term.to_owned())
    .bind("\r".to_owned())
    .bind("\n ".to_owned())
    .bind("\n\t".to_owned())
    .rows()?;
    let next = rows.get(LIMIT - 1).map(|row| row.7);
    let heads = rows.into_iter().filter_map(head);
    Ok((
        heads.filter(|head| shelf.shows(head.private)).collect(),
        next,
    ))
}

impl Shelf {
    fn shows(&self, private: bool) -> bool {
        self.right == Right::Owner || !private
    }
}
