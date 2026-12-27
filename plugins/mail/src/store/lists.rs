use acloud::db::{Statement, statement};
use acloud::prelude::*;

use super::turn::last;

#[derive(Clone, Default)]
pub struct Wish {
    pub folder: Option<i64>,
    pub text: String,
    pub label: String,
    pub unread: bool,
    pub starred: bool,
}

pub struct Page {
    pub talks: Vec<i64>,
    pub places: Vec<String>,
    pub next: Option<String>,
}

const ALL: &str = "SELECT h.talk, h.latest_at FROM head h
    WHERE h.person = $1 AND h.folder = $2 AND (h.latest_at, h.talk) < ($3, $4)
    ORDER BY h.latest_at DESC, h.talk DESC LIMIT $5";
const STARRED: &str = "SELECT h.talk, h.latest_at FROM head h
    WHERE h.person = $1 AND h.folder = $2 AND (h.latest_at, h.talk) < ($3, $4) AND h.starred
    ORDER BY h.latest_at DESC, h.talk DESC LIMIT $5";
const UNREAD: &str = "SELECT h.talk, h.latest_at FROM head h
    WHERE h.person = $1 AND h.folder = $2 AND (h.latest_at, h.talk) < ($3, $4) AND h.unread > 0
    ORDER BY h.latest_at DESC, h.talk DESC LIMIT $5";
const LABELLED: &str = "SELECT t.talk, t.latest_at FROM tag t
    WHERE t.person = $1 AND t.folder = $2 AND (t.latest_at, t.talk) < ($3, $4) AND t.keyword = $6
    ORDER BY t.latest_at DESC, t.talk DESC LIMIT $5";
const NARROWED: &str = "SELECT h.talk, h.latest_at FROM head h
    WHERE h.person = $1 AND h.folder = $2 AND (h.latest_at, h.talk) < ($3, $4)
        AND ($6 = '' OR EXISTS (SELECT 1 FROM tag t
            WHERE t.talk = h.talk AND t.folder = h.folder AND t.keyword = $6))
        AND (NOT $7 OR h.unread > 0) AND (NOT $8 OR h.starred)
        AND ($9 = '' OR h.talk IN (SELECT l.talk FROM letter l WHERE l.person = $1
            AND (l.subject || '\n' || l.sender || '\n' || l.recipients || '\n' || l.copies)
                ILIKE $9 ESCAPE '!'))
    ORDER BY h.latest_at DESC, h.talk DESC LIMIT $5";

pub fn pattern(text: &str) -> String {
    let text = text.trim();
    if text.is_empty() {
        return String::new();
    }
    let escaped = text
        .replace('!', "!!")
        .replace('%', "!%")
        .replace('_', "!_");
    format!("%{escaped}%")
}

fn place(after: Option<&str>) -> Result<(Timestamp, i64)> {
    let Some(after) = after else {
        return Ok((Timestamp::from_unix_seconds(253_402_300_000), i64::MAX));
    };
    let read = |(at, talk): (&str, &str)| Some((at.parse().ok()?, talk.parse().ok()?));
    let (at, talk) = after
        .split_once('.')
        .and_then(read)
        .ok_or_else(Error::not_found)?;
    Ok((Timestamp::from_unix_micros(at), talk))
}

fn asked(wish: &Wish) -> Statement {
    let has_label = !wish.label.is_empty();
    match (has_label, wish.unread, wish.starred, wish.text.is_empty()) {
        (false, false, false, true) => statement(ALL),
        (false, false, true, true) => statement(STARRED),
        (false, true, false, true) => statement(UNREAD),
        (true, false, false, true) => statement(LABELLED),
        _ => statement(NARROWED),
    }
}

pub fn talks(person: &str, wish: &Wish, after: Option<&str>, limit: u32) -> Result<Page> {
    let (at, talk) = place(after)?;
    let is_narrowed = !wish.text.is_empty()
        || [!wish.label.is_empty(), wish.unread, wish.starred]
            .iter()
            .filter(|one| **one)
            .count()
            > 1;
    let mut asked = asked(wish)
        .bind(person.to_owned())
        .bind(wish.folder.unwrap_or(0))
        .bind(at)
        .bind(talk)
        .bind(i64::from(limit));
    if is_narrowed || !wish.label.is_empty() {
        asked = asked.bind(wish.label.to_ascii_lowercase());
    }
    if is_narrowed {
        asked = asked
            .bind(wish.unread)
            .bind(wish.starred)
            .bind(pattern(&wish.text));
    }
    let found = asked.rows::<(i64, Timestamp)>()?;
    let is_full = found.len() == limit as usize;
    let places = found
        .iter()
        .map(|(talk, at)| format!("{}.{talk}", at.unix_micros()));
    let places: Vec<String> = places.collect();
    Ok(Page {
        next: places.last().filter(|_| is_full).cloned(),
        places,
        talks: found.into_iter().map(|(talk, _)| talk).collect(),
    })
}

pub fn labels(person: &str) -> Result<Vec<String>> {
    let found = statement("SELECT DISTINCT keyword FROM tag WHERE person = $1 ORDER BY 1")
        .bind(person.to_owned())
        .rows::<(String,)>()?;
    Ok(found.into_iter().map(|(word,)| word).collect())
}

pub struct News {
    pub token: String,
    pub talks: Vec<i64>,
    pub more: bool,
}

pub fn news(person: &str, token: &str, limit: u32) -> Result<News> {
    let now = last(person)?;
    let nothing = |token: String| News {
        token,
        talks: Vec::new(),
        more: false,
    };
    let read = |(seq, talk): (&str, &str)| Some((seq.parse().ok()?, talk.parse().ok()?));
    let from: Option<(i64, i64)> = token.split_once('.').and_then(read);
    let Some((seq, talk)) = from else {
        return Ok(nothing(format!("{now}.{}", i64::MAX)));
    };
    let found = statement(
        "SELECT t.id, t.seq FROM talk t WHERE t.person = $1 AND (t.seq, t.id) > ($2, $3)
         ORDER BY t.seq, t.id LIMIT $4",
    )
    .bind(person.to_owned())
    .bind(seq)
    .bind(talk)
    .bind(i64::from(limit))
    .rows::<(i64, i64)>()?;
    let more = found.len() == limit as usize;
    let end = found.last().copied();
    let token = match end {
        Some((talk, seq)) if more => format!("{seq}.{talk}"),
        _ => format!("{}.{}", end.map_or(now, |(_, seq)| seq.max(now)), i64::MAX),
    };
    Ok(News {
        token,
        talks: found.into_iter().map(|(talk, _)| talk).collect(),
        more,
    })
}
