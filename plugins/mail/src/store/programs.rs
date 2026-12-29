use std::collections::BTreeSet;
use std::fmt::Write as _;

use acloud::blobs;
use acloud::db::statement;
use acloud::prelude::*;

use super::folders::find;
use super::shift;
use super::tables::Shelf;
use super::turn::{Turn, numbers};
use super::{Chosen, Marks};
use crate::mime::Part;
use crate::wire::packed::text_of;

const RUNS_AT_ONCE: i64 = 50_000;
const MOST_ROOM: usize = 700 * 1024;
const MOST_LINES: i64 = 1000;
const MOST_START: u64 = 256 * 1024;

macro_rules! runs {
    ($from:literal, $seq:literal) => {
        concat!(
            "SELECT string_agg(CASE WHEN r.low = r.high THEN r.low::text
                ELSE r.low || ':' || r.high END, ',' ORDER BY r.low), max(r.high), coalesce(sum(r.many), 0)::bigint
            FROM (SELECT min(s.uid) AS low, max(s.uid) AS high, count(*) AS many FROM (
                SELECT p.uid, p.uid - row_number() OVER (ORDER BY p.uid) AS run FROM ",
            $from,
            " p WHERE p.folder = $1 AND p.uid > $2 AND ",
            $seq,
            " > $3 ORDER BY p.uid LIMIT $4) s GROUP BY s.run) r"
        )
    };
}

const HERE: &str = runs!("slot", "p.seq");
const GONE: &str = runs!("expunged", "p.seq");

fn runs(text: &'static str, folder: i64, after: i64, since: i64) -> Result<String> {
    let mut all = String::new();
    let mut after = after;
    loop {
        let found = statement(text)
            .bind(folder)
            .bind(after)
            .bind(since)
            .bind(RUNS_AT_ONCE)
            .one::<(Option<String>, Option<i64>, i64)>()?;
        let Some((Some(some), Some(last), count)) = found else {
            return Ok(all);
        };
        let _ = write!(all, "{some},");
        if count < RUNS_AT_ONCE {
            return Ok(all);
        }
        after = last;
    }
}

#[data]
#[derive(Clone)]
pub struct Shown {
    pub id: i64,
    pub name: String,
    pub kind: String,
    pub validity: i64,
    pub next_uid: i64,
    pub seq: i64,
}

impl From<Shelf> for Shown {
    fn from(shelf: Shelf) -> Self {
        Self {
            id: shelf.id.into(),
            name: shelf.name,
            kind: shelf.kind,
            validity: shelf.validity,
            next_uid: shelf.next_uid,
            seq: shelf.seq.max(1),
        }
    }
}

#[data]
pub struct Opened {
    pub folder: Shown,
    pub uids: String,
    pub unseen: Option<i64>,
}

pub fn opened(person: &str, folder: i64) -> Result<Opened> {
    let shelf = find(person, folder)?;
    let unseen = statement("SELECT min(uid) FROM slot WHERE folder = $1 AND NOT seen")
        .bind(folder)
        .one::<(Option<i64>,)>()?;
    Ok(Opened {
        folder: shelf.into(),
        uids: runs(HERE, folder, 0, 0)?,
        unseen: unseen.and_then(|(uid,)| uid),
    })
}

#[data]
pub struct Totals {
    pub letters: i64,
    pub unseen: i64,
    pub deleted: i64,
    pub size: i64,
}

pub fn totals(person: &str, folder: i64) -> Result<Totals> {
    find(person, folder)?;
    let found = statement(
        "SELECT count(*), count(*) FILTER (WHERE NOT p.seen), count(*) FILTER (WHERE p.deleted),
            coalesce(sum(l.size), 0)::bigint
         FROM slot p JOIN letter l ON l.id = p.letter WHERE p.folder = $1",
    )
    .bind(folder)
    .one::<(i64, i64, i64, i64)>()?;
    let (letters, unseen, deleted, size) = found.unwrap_or_default();
    Ok(Totals {
        letters,
        unseen,
        deleted,
        size,
    })
}

#[data]
#[derive(Clone, Default)]
#[serde(default)]
pub struct Line {
    pub uid: i64,
    pub letter: i64,
    pub size: i64,
    pub at: i64,
    pub seq: i64,
    pub seen: bool,
    pub answered: bool,
    pub flagged: bool,
    pub deleted: bool,
    pub draft: bool,
    pub keywords: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shape: Option<Part>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub start: String,
}

macro_rules! lines {
    ($which:literal) => {
        concat!(
            "SELECT jsonb_build_object('uid', p.uid, 'letter', p.letter, 'size', l.size,
                'at', cast(extract(epoch FROM l.arrived_at) AS bigint), 'seq', p.seq, 'seen', p.seen,
                'answered', p.answered, 'flagged', p.flagged, 'deleted', p.deleted, 'draft', p.draft,
                'keywords', p.keywords, 'shape', CASE WHEN $4 THEN l.shape END), l.blob
            FROM slot p JOIN letter l ON l.id = p.letter WHERE p.folder = $1 AND ",
            $which,
            " ORDER BY p.uid LIMIT $5"
        )
    };
}

const ASKED: &str =
    lines!("p.uid = ANY(cast(cast($2 AS text) AS bigint[])) AND cast($3 AS bigint) = 0");
const CHANGED: &str = lines!("p.seq > $3 AND p.uid > cast(cast($2 AS text) AS bigint)");

pub fn lines(person: &str, folder: i64, uids: &[i64], ahead: Option<u32>) -> Result<Vec<Line>> {
    find(person, folder)?;
    let found = statement(ASKED)
        .bind(folder)
        .bind(numbers(uids))
        .bind(0_i64)
        .bind(ahead.is_some())
        .bind(MOST_LINES)
        .rows::<(Json<Line>, String)>()?;
    let mut lines = Vec::new();
    let mut room = MOST_ROOM;
    for (Json(mut line), blob) in found {
        if let (Some(ahead), Some(shape)) = (ahead, &line.shape) {
            let most = shape.body.max(ahead.into()).min(MOST_START);
            let size = u32::try_from(most).unwrap_or(ahead);
            line.start = text_of(&blobs::get(&blob)?.read(0, size)?);
            let shape = acloud::serde_json::to_string(shape).map_err(Error::internal)?;
            let used = line.start.len() + shape.len();
            if used > room && !lines.is_empty() {
                break;
            }
            room = room.saturating_sub(used);
        }
        lines.push(line);
    }
    Ok(lines)
}

#[data]
pub struct Since {
    pub seq: i64,
    pub gone: String,
    pub new: String,
    pub lines: Vec<Line>,
}

pub fn since(person: &str, folder: i64, seq: i64, last: i64) -> Result<Since> {
    let shelf = find(person, folder)?;
    let mut found = Since {
        seq: shelf.seq.max(1),
        gone: String::new(),
        new: String::new(),
        lines: Vec::new(),
    };
    if shelf.seq > seq {
        found.gone = runs(GONE, folder, 0, seq)?;
        found.new = runs(HERE, folder, last, 0)?;
    }
    Ok(found)
}

pub fn changed(person: &str, folder: i64, seq: i64, after: i64) -> Result<Vec<Line>> {
    find(person, folder)?;
    let found = statement(CHANGED)
        .bind(folder)
        .bind(after.to_string())
        .bind(seq)
        .bind(false)
        .bind(MOST_LINES)
        .rows::<(Json<Line>, String)>()?;
    Ok(found.into_iter().map(|(line, _)| line.0).collect())
}

pub fn piece(person: &str, letter: i64, start: u64, size: u32) -> Result<String> {
    let found = statement("SELECT blob FROM letter WHERE id = $1 AND person = $2")
        .bind(letter)
        .bind(person.to_owned())
        .one::<(String,)>()?;
    let (blob,) = found.ok_or_else(Error::not_found)?;
    Ok(text_of(&blobs::get(&blob)?.read(start, size)?))
}

pub fn newer(person: &str, folder: i64, uids: &[i64], seq: i64) -> Result<Vec<i64>> {
    find(person, folder)?;
    let found = statement(
        "SELECT uid FROM slot WHERE folder = $1 AND seq > $3
         AND uid = ANY(cast(cast($2 AS text) AS bigint[])) ORDER BY uid",
    )
    .bind(folder)
    .bind(numbers(uids))
    .bind(seq)
    .rows::<(i64,)>()?;
    Ok(found.into_iter().map(|(uid,)| uid).collect())
}

fn deleted(folder: i64, after: i64) -> Result<Vec<i64>> {
    let found = statement(
        "SELECT uid FROM slot WHERE folder = $1 AND uid > $2 AND deleted ORDER BY uid LIMIT $3",
    )
    .bind(folder)
    .bind(after)
    .bind(MOST_LINES)
    .rows::<(i64,)>()?;
    Ok(found.into_iter().map(|(uid,)| uid).collect())
}

pub fn expunge(person: &str, folder: i64, only: Option<Vec<i64>>) -> Result<()> {
    find(person, folder)?;
    let only = only.map(|uids| uids.into_iter().collect::<BTreeSet<i64>>());
    let mut turn = None;
    let mut after = 0;
    loop {
        let mut uids = deleted(folder, after)?;
        let Some(last) = uids.last().copied() else {
            return Ok(());
        };
        after = last;
        uids.retain(|uid| only.as_ref().is_none_or(|only| only.contains(uid)));
        if uids.is_empty() {
            continue;
        }
        let turn = match &mut turn {
            Some(turn) => turn,
            None => turn.insert(Turn::take(person)?),
        };
        shift::expunge(turn, folder, &uids)?;
    }
}

#[data]
pub struct Marked {
    pub seq: i64,
    pub refused: Vec<i64>,
}

pub fn mark(
    person: &str,
    (folder, mut uids): (i64, Vec<i64>),
    marks: &Marks,
    since: Option<i64>,
) -> Result<Marked> {
    let turn = Turn::take(person)?;
    let refused = match since {
        Some(since) => newer(&turn.person, folder, &uids, since)?,
        None => Vec::new(),
    };
    uids.retain(|uid| !refused.contains(uid));
    super::mark(&turn, &Chosen::Uids(folder, &uids), marks)?;
    let seq = turn.seq;
    Ok(Marked { seq, refused })
}
