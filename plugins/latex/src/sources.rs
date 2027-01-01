use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::json;
use acloud::sharing::accessible;

use crate::long::{self, Place};

const FEWEST: usize = 3;
const MOST_WORDS: usize = 8;
const MOST_FILES: i64 = 40;
const MOST_READ: i64 = 6 * 1024 * 1024;
const MOST_IN_VAIN: usize = 200_000;
const MOST_ENTRY: usize = 20_000;
const MOST: usize = 12;

#[data(response)]
pub struct Elsewhere {
    pub project: String,
    pub entry: String,
}

fn whole(from: &str) -> Option<&str> {
    let mut depth = 0_usize;
    for (at, one) in from.bytes().enumerate().take(MOST_ENTRY) {
        match one {
            b'{' => depth += 1,
            b'}' if depth == 1 => return from.get(..=at),
            b'}' => depth = depth.checked_sub(1)?,
            _ => {}
        }
    }
    None
}

pub fn entries(body: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut in_vain = 0;
    let mut next = 0;
    for (at, _) in body.match_indices('@') {
        let is_start = at == 0 || body.as_bytes().get(at - 1) == Some(&b'\n');
        if !is_start || at < next {
            continue;
        }
        let rest = body.get(at..).unwrap_or_default();
        if let Some(entry) = whole(rest) {
            next = at + entry.len();
            found.push(entry);
        } else {
            in_vain += rest.len().min(MOST_ENTRY);
        }
        if in_vain > MOST_IN_VAIN {
            break;
        }
    }
    found
}

fn key(entry: &str) -> Option<String> {
    let (kind, rest) = entry.split_once('{')?;
    let kind = kind.trim().to_lowercase();
    if ["@string", "@comment", "@preamble"].contains(&kind.as_str()) {
        return None;
    }
    let (key, _) = rest.split_once(',')?;
    let key = key.trim();
    (!key.is_empty() && !key.contains(char::is_whitespace)).then(|| key.to_lowercase())
}

pub fn elsewhere(here: Id, typed: &str) -> Result<Vec<Elsewhere>> {
    let typed = typed.to_lowercase();
    let words: Vec<&str> = typed.split_whitespace().take(MOST_WORDS).collect();
    if words.iter().map(|word| word.chars().count()).sum::<usize>() < FEWEST {
        return Ok(Vec::new());
    }
    let held = accessible("project", "view")?;
    let ids: Vec<i64> = held.iter().filter_map(|one| one.id.parse().ok()).collect();
    let files: Vec<(String, Id, i64)> = statement(
        "SELECT p.title, e.id, octet_length(e.body)::bigint FROM entry e JOIN project p ON p.id = e.project
         WHERE p.id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
           AND p.id <> $2 AND p.trashed_at IS NULL
           AND e.kind = 'text' AND lower(e.path) LIKE '%.bib'
           AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($3) word
                           WHERE strpos(lower(e.body), word) = 0)
         ORDER BY p.changed_at DESC, e.id LIMIT $4",
    )
    .bind(Json(json!(ids)))
    .bind(here)
    .bind(Json(json!(words)))
    .bind(MOST_FILES)
    .rows()?;
    let mut known = BTreeSet::new();
    let mut found = Vec::new();
    let mut left = MOST_READ;
    for (project, file, size) in files {
        if size > left {
            continue;
        }
        left -= size;
        let body = long::read(Place::Entry, file)?;
        for entry in entries(&body) {
            let lower = entry.to_lowercase();
            let is_wanted = words.iter().all(|word| lower.contains(word));
            if is_wanted && key(entry).is_some_and(|key| known.insert(key)) {
                found.push(Elsewhere {
                    project: project.clone(),
                    entry: entry.to_owned(),
                });
                if found.len() == MOST {
                    return Ok(found);
                }
            }
        }
    }
    Ok(found)
}
