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

macro_rules! rows_by {
    ($column:literal) => {
        concat!("SELECT jsonb_build_object('id', l.id, 'talk', l.talk, 'subject', l.subject,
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
    WHERE l.person = $1 AND ", $column, " = ANY(cast(cast($2 AS text) AS bigint[]))
    ORDER BY l.arrived_at, l.id LIMIT $3")
    };
}

const BY_TALK: &str = rows_by!("l.talk");
const BY_LETTER: &str = rows_by!("l.id");
const MOST_ROWS: i64 = 500;

pub fn rows(person: &str, ids: &[i64], by_talk: bool) -> Result<Vec<Found>> {
    let text = if by_talk { BY_TALK } else { BY_LETTER };
    let found = statement(text)
        .bind(person.to_owned())
        .bind(numbers(ids))
        .bind(MOST_ROWS)
        .rows::<(Json<Found>,)>()?;
    Ok(found.into_iter().map(|(row,)| row.0).collect())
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
