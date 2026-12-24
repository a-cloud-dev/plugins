use std::collections::{BTreeMap, BTreeSet};

use acloud::db::statement;
use acloud::prelude::*;
use acloud::search::{Batch, Entry};
use acloud::serde_json::{Value, json};

use crate::jobs;
use crate::tables::{NewPageText, PageText};

const MOST_WORDS: usize = 4000;
const MOST_LETTERS: usize = 60;
const MOST_SUBJECTS: usize = 10;
const MOST_TITLE_BYTES: usize = 300;
const MOST_TEXT_BYTES: usize = 24_000;
const MOST_BODY: usize = 200_000;
pub const AT_ONCE: usize = 40;
pub const IN_ONE_JOB: usize = 400;
const ONE_SAVE_HOLDS: usize = 1024 * 1024;
const _: () = assert!(AT_ONCE * (MOST_TEXT_BYTES + 1000) < ONE_SAVE_HOLDS);

pub fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| word.to_lowercase().chars().take(MOST_LETTERS).collect())
        .take(MOST_WORDS * 10)
        .collect()
}

pub fn line(text: &str) -> String {
    let words: Vec<String> = words(text).into_iter().collect();
    format!(" {} ", words.join(" "))
}

fn by_letter(words: impl IntoIterator<Item = String>, titled: bool, rows: &mut Vec<Value>) {
    let mut lines: BTreeMap<char, String> = BTreeMap::new();
    for word in words {
        let Some(letter) = word.chars().next() else {
            continue;
        };
        let line = lines.entry(letter).or_insert_with(|| " ".to_owned());
        line.push_str(&word);
        line.push(' ');
    }
    let found = lines
        .into_iter()
        .map(|(letter, words)| json!({"letter": letter, "titled": titled, "words": words}));
    rows.extend(found);
}

pub fn by_letters(text: &str) -> Vec<Value> {
    let mut rows = Vec::new();
    by_letter(words(text).into_iter().take(MOST_WORDS), false, &mut rows);
    rows
}

pub fn write_text(page: Id, title: &str, body: &str) -> Result<()> {
    statement("DELETE FROM page_text WHERE page = $1")
        .bind(page)
        .execute()?;
    PageText::insert(NewPageText {
        page,
        body: body.chars().take(MOST_BODY).collect(),
    })?;
    let mut rows = Vec::new();
    by_letter(words(title), true, &mut rows);
    rows.extend(by_letters(body));
    statement("DELETE FROM page_words WHERE page = $1")
        .bind(page)
        .execute()?;
    statement(
        "INSERT INTO page_words (page, letter, titled, words)
         SELECT $1, row.value ->> 'letter', (row.value ->> 'titled')::boolean, row.value ->> 'words'
         FROM jsonb_array_elements($2) AS row",
    )
    .bind(page)
    .bind(Json(json!(rows)))
    .execute()?;
    Ok(())
}

fn fitting(text: &str, bytes: usize) -> String {
    text[..text.floor_char_boundary(bytes)].to_owned()
}

type Row = (Id, Id, String, String, Timestamp, Option<Json<Value>>);

fn entry(row: Row) -> Option<Entry> {
    let (page, space, title, body, changed_at, guards) = row;
    let guards = guards.map(|found| found.0).unwrap_or_default();
    let mut about = vec![Subject::new("space", space)];
    let ids = guards.as_array().into_iter().flatten();
    about.extend(
        ids.filter_map(Value::as_i64)
            .map(|id| Subject::new("restriction", id)),
    );
    (about.len() <= MOST_SUBJECTS).then(|| Entry {
        id: page.to_string(),
        about,
        title: fitting(&title, MOST_TITLE_BYTES),
        text: fitting(&body, MOST_TEXT_BYTES),
        path: format!("/pages/{page}"),
        changed_at,
    })
}

fn entries(ids: &[Id]) -> Result<Vec<Entry>> {
    let rows: Vec<Row> = statement(
        "SELECT p.id, p.space, p.title, left(t.body, $2), coalesce(p.edited_at, p.created_at),
                (SELECT jsonb_agg(g.restriction) FROM guard g WHERE g.page = p.id AND g.kind = 'view')
         FROM wiki_page p JOIN page_text t ON t.page = p.id JOIN space s ON s.id = p.space
         WHERE p.id = ANY(ARRAY(SELECT value::bigint FROM jsonb_array_elements_text($1)))
           AND p.state = 'current' AND s.archived_at IS NULL",
    )
    .bind(Json(json!(ids)))
    .bind(i32::try_from(MOST_TEXT_BYTES)?)
    .rows()?;
    Ok(rows.into_iter().filter_map(entry).collect())
}

pub fn write(ids: &[Id]) -> Result<()> {
    let found = entries(ids)?;
    let gone: Vec<String> = ids
        .iter()
        .map(Id::to_string)
        .filter(|id| found.iter().all(|entry| &entry.id != id))
        .collect();
    if !gone.is_empty() {
        acloud::search::remove(&gone)?;
    }
    if !found.is_empty() {
        acloud::search::put(&found)?;
    }
    Ok(())
}

pub fn refresh(ids: &[Id]) -> Result<()> {
    if ids.len() <= AT_ONCE {
        return if ids.is_empty() { Ok(()) } else { write(ids) };
    }
    jobs::work::INDEX_PAGES.enqueue(&jobs::PageWork {
        pages: ids.to_vec(),
    })
}

pub fn everything(after: Option<String>, limit: u32) -> Result<Batch> {
    let after: i64 = after.and_then(|id| id.parse().ok()).unwrap_or(0);
    let limit = limit.min(u32::try_from(AT_ONCE)?);
    let rows: Vec<(Id,)> = statement(
        "SELECT p.id FROM wiki_page p JOIN space s ON s.id = p.space
         WHERE p.id > $1 AND p.published IS NOT NULL AND p.state = 'current' AND s.archived_at IS NULL
         ORDER BY p.id LIMIT $2",
    )
    .bind(after)
    .bind(i64::from(limit))
    .rows()?;
    let ids: Vec<Id> = rows.into_iter().map(|(id,)| id).collect();
    let is_full = ids.len() == limit as usize;
    let next = ids.last().filter(|_| is_full).map(Id::to_string);
    Ok(Batch {
        entries: entries(&ids)?,
        next,
    })
}

#[cfg(test)]
mod tests {
    use super::fitting;

    #[test]
    fn a_long_text_is_cut_between_letters() {
        assert_eq!(fitting("ä", 3), "ä");
        assert_eq!(fitting("xää", 4), "xä");
    }
}
