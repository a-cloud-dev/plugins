use acloud::blobs;
use acloud::db::statement;
use acloud::prelude::*;

use super::folders::find;
use super::lists::pattern;
use super::turn::numbers;
use crate::mime::{self, Part};

const AT_ONCE: i64 = 5000;
const MOST_HEAD: u64 = 256 * 1024;
const MOST_TEXT: u64 = 512 * 1024;

#[data]
#[derive(Clone, Default)]
#[serde(default)]
pub struct Hunt {
    pub seen: Option<bool>,
    pub answered: Option<bool>,
    pub flagged: Option<bool>,
    pub deleted: Option<bool>,
    pub draft: Option<bool>,
    pub word: Option<String>,
    pub has_word: bool,
    pub from: Option<i64>,
    pub before: Option<i64>,
    pub sent_from: Option<i64>,
    pub sent_before: Option<i64>,
    pub larger: Option<i64>,
    pub smaller: Option<i64>,
    pub seq: Option<i64>,
    pub place: String,
    pub text: String,
}

const HUNT: &str = "SELECT p.uid FROM slot p JOIN letter l ON l.id = p.letter
    WHERE p.folder = $1 AND p.uid > $2
    AND ($4 IS NULL OR p.seen = $4) AND ($5 IS NULL OR p.answered = $5)
    AND ($6 IS NULL OR p.flagged = $6) AND ($7 IS NULL OR p.deleted = $7)
    AND ($8 IS NULL OR p.draft = $8)
    AND ($9 IS NULL OR (p.keywords @> jsonb_build_array(cast($9 AS text))) = $10)
    AND ($11 IS NULL OR l.arrived_at >= to_timestamp(cast($11 AS bigint)))
    AND ($12 IS NULL OR l.arrived_at < to_timestamp(cast($12 AS bigint)))
    AND ($13 IS NULL OR (l.shape->'envelope'->>'at')::bigint >= $13)
    AND ($14 IS NULL OR (l.shape->'envelope'->>'at')::bigint < $14)
    AND ($15 IS NULL OR l.size > $15) AND ($16 IS NULL OR l.size < $16)
    AND ($17 IS NULL OR p.seq >= $17)
    AND ($18 = '' OR (CASE $18 WHEN 'subject' THEN l.subject WHEN 'from' THEN l.sender
        WHEN 'to' THEN l.recipients WHEN 'cc' THEN l.copies
        ELSE coalesce(l.shape->'envelope'->>'id', '') END) ILIKE $19 ESCAPE '!')
    ORDER BY p.uid LIMIT $3";

pub fn hunt(person: &str, folder: i64, wanted: &Hunt) -> Result<Vec<i64>> {
    find(person, folder)?;
    let text = match pattern(&wanted.text) {
        text if text.is_empty() => "_%".to_owned(),
        text => text,
    };
    let mut all = Vec::new();
    loop {
        let found = statement(HUNT)
            .bind(folder)
            .bind(all.last().copied().unwrap_or(0_i64))
            .bind(AT_ONCE)
            .bind(wanted.seen)
            .bind(wanted.answered)
            .bind(wanted.flagged)
            .bind(wanted.deleted)
            .bind(wanted.draft)
            .bind(wanted.word.clone())
            .bind(wanted.has_word)
            .bind(wanted.from)
            .bind(wanted.before)
            .bind(wanted.sent_from)
            .bind(wanted.sent_before)
            .bind(wanted.larger)
            .bind(wanted.smaller)
            .bind(wanted.seq)
            .bind(wanted.place.clone())
            .bind(text.clone())
            .rows::<(i64,)>()?;
        let is_last = i64::try_from(found.len()).unwrap_or(0) < AT_ONCE;
        all.extend(found.into_iter().map(|(uid,)| uid));
        if is_last {
            return Ok(all);
        }
    }
}

#[data]
#[derive(Clone)]
pub enum Inside {
    Head(String, String),
    Body(String),
    Everywhere(String),
}

fn holds(text: &str, wanted: &str) -> bool {
    text.to_lowercase().contains(wanted)
}

fn body_holds(blob: &blobs::Blob, shape: &Part, wanted: &str) -> Result<bool> {
    let found = mime::bodies(shape);
    let texts = found.plain.iter().chain(&found.html);
    for part in texts.filter(|part| part.kind.starts_with("text/")) {
        let size = u32::try_from(part.size().min(MOST_TEXT)).unwrap_or(u32::MAX);
        let text = mime::text_of(part, &blob.read(part.body, size)?);
        let is_there = match part.kind == "text/html" {
            true => holds(&mime::html_as_text(&text), wanted),
            false => holds(&text, wanted),
        };
        if is_there {
            return Ok(true);
        }
    }
    Ok(false)
}

fn head_holds(blob: &blobs::Blob, shape: &Part, name: &str, wanted: &str) -> Result<bool> {
    let size = u32::try_from(shape.body.min(MOST_HEAD)).unwrap_or(u32::MAX);
    let head = String::from_utf8_lossy(&blob.read(0, size)?).to_lowercase();
    let head = head.replace("\r\n ", " ").replace("\r\n\t", " ");
    Ok(head.lines().any(|line| match line.split_once(':') {
        Some((field, value)) => (name.is_empty() || field.trim() == name) && value.contains(wanted),
        None => false,
    }))
}

pub fn look(person: &str, folder: i64, uids: &[i64], inside: &Inside) -> Result<Vec<i64>> {
    find(person, folder)?;
    let found = statement(
        "SELECT p.uid, l.blob, l.shape, l.subject || ' ' || l.sender || ' ' || l.recipients
         FROM slot p JOIN letter l ON l.id = p.letter
         WHERE p.folder = $1 AND p.uid = ANY(cast(cast($2 AS text) AS bigint[])) ORDER BY p.uid",
    )
    .bind(folder)
    .bind(numbers(uids))
    .rows::<(i64, String, Json<Part>, String)>()?;
    let mut hits = Vec::new();
    for (uid, blob, Json(shape), line) in found {
        let blob = blobs::get(&blob)?;
        let is_hit = match inside {
            Inside::Head(name, text) => head_holds(&blob, &shape, name, &text.to_lowercase())?,
            Inside::Body(text) => body_holds(&blob, &shape, &text.to_lowercase())?,
            Inside::Everywhere(text) => {
                let text = text.to_lowercase();
                holds(&line, &text)
                    || head_holds(&blob, &shape, "", &text)?
                    || body_holds(&blob, &shape, &text)?
            }
        };
        if is_hit {
            hits.push(uid);
        }
    }
    Ok(hits)
}
