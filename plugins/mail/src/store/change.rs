use acloud::db::statement;
use acloud::prelude::*;

use super::settle::settle;
use super::turn::{Turn, numbers};

const MOST_WORDS: usize = 64;
const LONGEST_WORD: usize = 64;

#[data]
#[derive(Clone, Default)]
pub struct Words {
    pub add: Vec<String>,
    pub remove: Vec<String>,
    pub only: Option<Vec<String>>,
}

#[data]
#[derive(Clone, Default)]
pub struct Marks {
    pub seen: Option<bool>,
    pub answered: Option<bool>,
    pub flagged: Option<bool>,
    pub deleted: Option<bool>,
    pub draft: Option<bool>,
    pub words: Words,
}

pub enum Chosen<'a> {
    Letters(&'a [i64]),
    Uids(i64, &'a [i64]),
}

macro_rules! marking {
    ($chosen:literal) => {
        concat!(
            "WITH wanted AS (
        SELECT p.id, l.talk, p.folder,
            coalesce($5, p.seen) AS seen, coalesce($6, p.answered) AS answered,
            coalesce($7, p.flagged) AS flagged, coalesce($8, p.deleted) AS deleted,
            coalesce($9, p.draft) AS draft,
            CASE WHEN $10 THEN $11::text::jsonb
                WHEN $11 = '[]' AND $12 = '[]' THEN p.keywords
                ELSE coalesce((SELECT jsonb_agg(w.word ORDER BY w.word) FROM (
                    SELECT word FROM jsonb_array_elements_text(p.keywords) word
                    UNION SELECT word FROM jsonb_array_elements_text($11::text::jsonb) word
                    EXCEPT SELECT word FROM jsonb_array_elements_text($12::text::jsonb) word
                ) w), '[]'::jsonb) END AS keywords
        FROM slot p JOIN letter l ON l.id = p.letter
        WHERE l.person = $1 AND ",
            $chosen,
            " = ANY(cast(cast($4 AS text) AS bigint[]))
    ), done AS (
        UPDATE slot p SET seen = w.seen, answered = w.answered, flagged = w.flagged,
            deleted = w.deleted, draft = w.draft, keywords = w.keywords, seq = $2
        FROM wanted w WHERE p.id = w.id
            AND (w.seen, w.answered, w.flagged, w.deleted, w.draft, w.keywords)
            IS DISTINCT FROM (p.seen, p.answered, p.flagged, p.deleted, p.draft, p.keywords)
        RETURNING w.talk, w.folder, p.uid
    ), moved AS (
        UPDATE shelf f SET seq = $2 WHERE f.id IN (SELECT d.folder FROM done d) RETURNING f.id
    )
    SELECT talk, uid FROM done"
        )
    };
}

const OF_LETTERS: &str = marking!("$3 = 0 AND p.letter");
const OF_UIDS: &str = marking!("p.folder = $3 AND p.uid");

fn is_word(word: &str) -> bool {
    !word.is_empty()
        && word.len() <= LONGEST_WORD
        && word.bytes().all(|byte| {
            byte.is_ascii_graphic()
                && !matches!(byte, b'(' | b')' | b'{' | b'%' | b'*' | b'"' | b'\\' | b']')
        })
}

pub fn sorted(words: &[String]) -> Vec<String> {
    let mut all: Vec<String> = words
        .iter()
        .filter(|word| is_word(word))
        .map(|word| word.to_ascii_lowercase())
        .collect();
    all.sort_unstable();
    all.dedup();
    all.truncate(MOST_WORDS);
    all
}

fn listed(words: &[String]) -> Result<String> {
    acloud::serde_json::to_string(&sorted(words)).map_err(Error::internal)
}

pub fn mark(turn: &Turn, chosen: &Chosen<'_>, marks: &Marks) -> Result<Vec<i64>> {
    let (text, folder, ids) = match chosen {
        Chosen::Letters(ids) => (OF_LETTERS, 0, ids),
        Chosen::Uids(folder, ids) => (OF_UIDS, *folder, ids),
    };
    let words = &marks.words;
    let found = statement(text)
        .bind(turn.person.clone())
        .bind(turn.seq)
        .bind(folder)
        .bind(numbers(ids))
        .bind(marks.seen)
        .bind(marks.answered)
        .bind(marks.flagged)
        .bind(marks.deleted)
        .bind(marks.draft)
        .bind(words.only.is_some())
        .bind(listed(words.only.as_deref().unwrap_or(&words.add))?)
        .bind(listed(&words.remove)?)
        .rows::<(i64, i64)>()?;
    settle(turn, &found.iter().map(|one| one.0).collect::<Vec<_>>())?;
    Ok(found.into_iter().map(|one| one.1).collect())
}
