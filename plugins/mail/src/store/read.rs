use acloud::db::statement;
use acloud::prelude::*;

use super::tables::Enclosed;
use super::turn::numbers;
use crate::mime::Part;
use crate::proof::Proof;

#[data]
#[derive(Clone)]
pub struct Found {
    pub id: i64,
    pub talk: i64,
    pub folders: Vec<i64>,
    pub subject: String,
    pub sender: String,
    pub address: String,
    pub recipients: String,
    pub copies: String,
    pub keywords: Vec<String>,
    pub seen: bool,
    pub flagged: bool,
    pub draft: bool,
    pub answered: bool,
    pub handed: bool,
    pub preview: String,
    pub files: bool,
    pub enclosed: Vec<Enclosed>,
    pub way_out: String,
    pub size: i64,
    pub at: i64,
}

const OF_TALKS: &str = "SELECT id FROM (SELECT l.id, l.arrived_at, row_number() OVER
        (PARTITION BY l.talk ORDER BY l.arrived_at DESC, l.id DESC) AS place
        FROM letter l WHERE l.person = $1 AND l.talk = ANY(cast(cast($2 AS text) AS bigint[]))
        AND EXISTS (SELECT 1 FROM slot WHERE letter = l.id) ORDER BY place, l.id LIMIT $3) chosen
    ORDER BY arrived_at, id";
const ROWS: &str = "SELECT jsonb_build_object('id', l.id, 'talk', l.talk, 'subject', l.subject,
        'sender', l.sender, 'address', l.address, 'recipients', l.recipients, 'copies', l.copies,
        'preview', l.preview, 'files', l.files,
        'enclosed', coalesce(l.enclosed, '[]'::jsonb), 'size', l.size,
        'way_out', coalesce(l.way_out, ''),
        'at', cast(extract(epoch FROM l.arrived_at) * 1000000 AS bigint),
        'folders', p.folders, 'seen', p.seen, 'flagged', p.flagged, 'draft', p.draft,
        'answered', p.answered, 'handed', coalesce(l.delivery LIKE 'send:%', false),
        'keywords', coalesce(k.words, '[]'::jsonb))
    FROM letter l
    JOIN LATERAL (SELECT jsonb_agg(folder ORDER BY folder) AS folders, bool_and(seen) AS seen,
        bool_or(flagged) AS flagged, bool_or(draft) AS draft, bool_or(answered) AS answered
        FROM slot WHERE letter = l.id HAVING count(*) > 0) p ON true
    LEFT JOIN LATERAL (SELECT jsonb_agg(DISTINCT word) AS words FROM slot q
        CROSS JOIN LATERAL jsonb_array_elements_text(q.keywords) word
        WHERE q.letter = l.id) k ON true
    WHERE l.person = $1 AND l.id = ANY(cast(cast($2 AS text) AS bigint[]))
    ORDER BY l.arrived_at, l.id";
pub const A_PORTION: usize = 4000;
const MOST_AT_ONCE: i64 = 4000;
const ROWS_AT_ONCE: usize = 250;

pub fn of_talks(person: &str, talks: &[i64]) -> Result<Vec<i64>> {
    let found = statement(OF_TALKS)
        .bind(person.to_owned())
        .bind(numbers(talks))
        .bind(MOST_AT_ONCE)
        .rows::<(i64,)>()?;
    Ok(found.into_iter().map(|(id,)| id).collect())
}

pub fn last_place() -> Result<i64> {
    let found = statement("SELECT max(id) FROM slot").one::<(Option<i64>,)>()?;
    Ok(found.and_then(|(id,)| id).unwrap_or(0))
}

pub fn older(person: &str, talks: &[i64], than: i64, place: i64) -> Result<Vec<i64>> {
    let found = statement(
        "SELECT l.id FROM letter l WHERE l.person = $1 AND l.id < $3
            AND l.talk = ANY(cast(cast($2 AS text) AS bigint[]))
            AND EXISTS (SELECT 1 FROM slot WHERE letter = l.id)
            AND NOT EXISTS (SELECT 1 FROM slot WHERE letter = l.id AND id > $4)
         ORDER BY l.id DESC LIMIT $5",
    )
    .bind(person.to_owned())
    .bind(numbers(talks))
    .bind(than)
    .bind(place)
    .bind(MOST_AT_ONCE)
    .rows::<(i64,)>()?;
    Ok(found.into_iter().map(|(id,)| id).collect())
}

pub fn inside(person: &str, folder: i64, limit: i64) -> Result<Vec<i64>> {
    let found = statement(
        "SELECT s.letter FROM slot s JOIN shelf f ON f.id = s.folder
         WHERE f.person = $1 AND f.id = $2 ORDER BY s.id LIMIT $3",
    )
    .bind(person.to_owned())
    .bind(folder)
    .bind(limit)
    .rows::<(i64,)>()?;
    Ok(found.into_iter().map(|(id,)| id).collect())
}

pub fn within(person: &str, talk: i64, folder: i64, than: i64) -> Result<Vec<i64>> {
    let found = statement(
        "SELECT l.id FROM letter l JOIN slot s ON s.letter = l.id
         WHERE l.person = $1 AND l.talk = $2 AND s.folder = $3 AND l.id < $4
         ORDER BY l.id DESC LIMIT $5",
    )
    .bind(person.to_owned())
    .bind(talk)
    .bind(folder)
    .bind(than)
    .bind(MOST_AT_ONCE)
    .rows::<(i64,)>()?;
    Ok(found.into_iter().map(|(id,)| id).collect())
}

pub fn labelled(person: &str, keyword: &str, limit: i64) -> Result<Vec<i64>> {
    let found = statement(
        "SELECT DISTINCT l.id FROM tag t JOIN letter l ON l.talk = t.talk
            JOIN slot s ON s.letter = l.id
         WHERE t.person = $1 AND t.keyword = $2 AND s.keywords @> to_jsonb(cast($2 AS text))
         ORDER BY l.id LIMIT $3",
    )
    .bind(person.to_owned())
    .bind(keyword.to_owned())
    .bind(limit)
    .rows::<(i64,)>()?;
    Ok(found.into_iter().map(|(id,)| id).collect())
}

pub fn senders(person: &str, talks: &[i64], but: &[i64]) -> Result<Vec<(i64, String)>> {
    statement(
        "SELECT DISTINCT l.talk, lower(l.address) FROM letter l JOIN slot s ON s.letter = l.id
         WHERE l.person = $1 AND l.talk = ANY(cast(cast($2 AS text) AS bigint[]))
            AND s.folder <> ALL(cast(cast($3 AS text) AS bigint[])) LIMIT $4",
    )
    .bind(person.to_owned())
    .bind(numbers(talks))
    .bind(numbers(but))
    .bind(MOST_AT_ONCE)
    .rows::<(i64, String)>()
}

pub fn rows(person: &str, letters: &[i64]) -> Result<Vec<Found>> {
    let mut all = Vec::with_capacity(letters.len());
    for some in letters.chunks(ROWS_AT_ONCE) {
        let found = statement(ROWS)
            .bind(person.to_owned())
            .bind(numbers(some))
            .rows::<(Json<Found>,)>()?;
        all.extend(found.into_iter().map(|(row,)| row.0));
    }
    all.sort_by_key(|row| (row.at, row.id));
    Ok(all)
}

pub struct Content {
    pub id: i64,
    pub blob: String,
    pub shape: Part,
    pub proof: Option<Proof>,
}

pub fn contents(person: &str, ids: &[i64]) -> Result<Vec<Content>> {
    let found = statement(
        "SELECT id, blob, shape, proof FROM letter
         WHERE person = $1 AND id = ANY(cast(cast($2 AS text) AS bigint[])) ORDER BY id",
    )
    .bind(person.to_owned())
    .bind(numbers(ids))
    .rows::<(i64, String, Json<Part>, Option<Json<Proof>>)>()?;
    let contents = found.into_iter().map(|(id, blob, shape, proof)| Content {
        id,
        blob,
        shape: shape.0,
        proof: proof.map(|proof| proof.0),
    });
    Ok(contents.collect())
}

pub fn newest() -> Result<i64> {
    let found = statement("SELECT id FROM letter ORDER BY id DESC LIMIT 1").one::<(i64,)>()?;
    Ok(found.map_or(0, |(id,)| id))
}

pub fn lately_read(person: &str, folder: i64, limit: i64) -> Result<Vec<String>> {
    let found = statement(
        "SELECT l.subject FROM letter l WHERE l.person = $1 AND EXISTS
           (SELECT 1 FROM slot s WHERE s.letter = l.id AND s.folder = $2 AND s.seen)
         ORDER BY l.arrived_at DESC LIMIT $3",
    )
    .bind(person.to_owned())
    .bind(folder)
    .bind(limit)
    .rows::<(String,)>()?;
    Ok(found.into_iter().map(|(subject,)| subject).collect())
}

pub fn marked(person: &str, folder: i64, word: &str, limit: i64) -> Result<Vec<i64>> {
    let found = statement(
        "SELECT l.id FROM tag t JOIN letter l ON l.talk = t.talk
            JOIN slot s ON s.letter = l.id AND s.folder = t.folder
         WHERE t.person = $1 AND t.folder = $2 AND t.keyword = $3
            AND s.keywords @> to_jsonb(cast($3 AS text))
         ORDER BY l.arrived_at DESC, l.id DESC LIMIT $4",
    )
    .bind(person.to_owned())
    .bind(folder)
    .bind(word.to_owned())
    .bind(limit)
    .rows::<(i64,)>()?;
    Ok(found.into_iter().map(|(id,)| id).collect())
}
