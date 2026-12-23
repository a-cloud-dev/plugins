use std::time::Duration;

use acloud::prelude::*;

use crate::access::Access;
use crate::index;
use crate::names::{Names, PersonRef};

const MOST_HITS: i64 = 50;
const TERMS: usize = 6;
const MOST_EDITORS: i64 = 100;

#[data]
#[derive(Clone, Default)]
pub struct Filter {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub space: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub days: String,
    #[serde(default)]
    pub titles: String,
}

#[data]
pub struct Hit {
    pub id: Id,
    pub title: String,
    pub emoji: String,
    pub space: String,
    pub excerpt: String,
    pub editor: Option<String>,
    pub edited_at: Option<Timestamp>,
}

#[data]
pub struct Found {
    pub id: Id,
    pub title: String,
    pub space: String,
    pub space_id: Id,
}

type Row = (
    Id,
    String,
    String,
    String,
    String,
    Option<String>,
    Option<Timestamp>,
    i32,
);

fn terms(query: &str) -> Vec<String> {
    let short: String = query.chars().take(200).collect();
    let mut found: Vec<String> = index::words(&short).into_iter().collect();
    found.sort_by_key(|word| std::cmp::Reverse(word.chars().count()));
    found.truncate(TERMS);
    found
}

fn since(days: &str) -> Option<Timestamp> {
    let days: u64 = days.parse().ok().filter(|days| *days > 0)?;
    Some(Timestamp::now().minus(Duration::from_secs(days.min(36_500) * 86_400)))
}

fn present(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

pub fn search(access: &Access, filter: &Filter) -> Result<Vec<Hit>> {
    let words = terms(&filter.q);
    let has_filter = [&filter.space, &filter.label, &filter.author, &filter.days]
        .iter()
        .any(|value| !value.trim().is_empty());
    if words.is_empty() && !(has_filter && filter.q.trim().is_empty()) {
        return Ok(Vec::new());
    }
    let rows = if words.is_empty() {
        by_filter(access, filter)?
    } else {
        by_words(access, filter, &words)?
    };
    let names = Names::of(rows.iter().filter_map(|row| row.5.as_ref()))?;
    let shown = rows.into_iter().map(|row| Hit {
        id: row.0,
        title: row.1,
        emoji: row.2,
        space: row.3,
        excerpt: row.4,
        editor: row.5.map(|person| names.name(&person)),
        edited_at: row.6,
    });
    Ok(shown.collect())
}

fn begins(word: &str) -> String {
    format!(" {word}")
}

fn by_words(access: &Access, filter: &Filter, words: &[String]) -> Result<Vec<Row>> {
    let first = words.first().map_or("", String::as_str);
    let more: Vec<String> = words.iter().skip(1).map(|word| begins(word)).collect();
    access
        .ask(crate::visible_with!(
            "hit AS MATERIALIZED (
                 SELECT p.id, p.title, p.emoji, s.name, p.editor, p.edited_at,
                     (CASE WHEN starts_with(lower(p.title), lower($12)) THEN 4 ELSE 0 END
                      + CASE WHEN strpos(t.title_words, $5) > 0 THEN 2 ELSE 0 END)::int AS rank
                 FROM page_text t JOIN wiki_page p ON p.id = t.page JOIN space s ON s.id = p.space
                 WHERE strpos(CASE WHEN $14 THEN t.title_words ELSE t.words END, $5) > 0
                   AND ($6::jsonb IS NULL OR NOT EXISTS (
                       SELECT 1 FROM jsonb_array_elements_text($6::jsonb) AS more
                       WHERE strpos(CASE WHEN $14 THEN t.title_words ELSE t.words END, more.value) = 0))
                   AND p.state = 'current' AND s.archived_at IS NULL AND p.published IS NOT NULL
                   AND ($7::text IS NULL OR s.key = $7)
                   AND ($8::text IS NULL OR EXISTS (SELECT 1 FROM page_label l WHERE l.page = p.id AND l.label = $8))
                   AND ($9::text IS NULL OR p.editor = $9)
                   AND ($10::timestamptz IS NULL OR p.edited_at >= $10) AND ",
            crate::may_see!(),
            " ORDER BY rank DESC, p.edited_at DESC, p.id LIMIT $13)
             SELECT h.id, h.title, h.emoji, h.name,
                 substr(t.body, greatest(strpos(lower(t.body), $11) - 60, 1), 220),
                 h.editor, h.edited_at, h.rank
             FROM hit h JOIN page_text t ON t.page = h.id
             ORDER BY h.rank DESC, h.edited_at DESC, h.id"
        ))
        .bind(begins(first))
        .bind((!more.is_empty()).then(|| Json(more)))
        .bind(present(&filter.space))
        .bind(present(&filter.label))
        .bind(author(access, filter))
        .bind(since(&filter.days))
        .bind(first.to_owned())
        .bind(filter.q.trim().to_owned())
        .bind(MOST_HITS)
        .bind(!filter.titles.is_empty())
        .rows()
}

fn by_filter(access: &Access, filter: &Filter) -> Result<Vec<Row>> {
    access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, s.name, p.excerpt, p.editor, p.edited_at, 0
             FROM wiki_page p JOIN space s ON s.id = p.space
             WHERE p.state = 'current' AND s.archived_at IS NULL AND p.published IS NOT NULL
               AND ($5::text IS NULL OR s.key = $5)
               AND ($6::text IS NULL OR EXISTS (SELECT 1 FROM page_label l WHERE l.page = p.id AND l.label = $6))
               AND ($7::text IS NULL OR p.editor = $7)
               AND ($8::timestamptz IS NULL OR p.edited_at >= $8) AND ",
            crate::may_see!(),
            " ORDER BY p.edited_at DESC, p.id LIMIT $9"
        ))
        .bind(present(&filter.space))
        .bind(present(&filter.label))
        .bind(author(access, filter))
        .bind(since(&filter.days))
        .bind(MOST_HITS)
        .rows()
}

fn author(access: &Access, filter: &Filter) -> Option<String> {
    match filter.author.as_str() {
        "me" => Some(access.me().to_owned()),
        other => present(other),
    }
}

pub fn by_title(access: &Access, query: &str) -> Result<Vec<Found>> {
    let query: String = query.trim().to_lowercase().chars().take(200).collect();
    let rows: Vec<(Id, String, String, Id)> = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, s.name, s.id FROM wiki_page p JOIN space s ON s.id = p.space
             WHERE p.state = 'current' AND s.archived_at IS NULL AND p.published IS NOT NULL
               AND strpos(lower(p.title), $5) > 0 AND ",
            crate::may_see!(),
            " ORDER BY starts_with(lower(p.title), $5) DESC, p.edited_at DESC, p.id LIMIT 50"
        ))
        .bind(query)
        .rows()?;
    let shown = rows.into_iter().map(|(id, title, space, space_id)| Found {
        id,
        title,
        space,
        space_id,
    });
    Ok(shown.collect())
}

pub fn editors(access: &Access) -> Result<Vec<PersonRef>> {
    let rows: Vec<(String,)> = access
        .ask(crate::visible!(
            "SELECT p.editor FROM wiki_page p
             WHERE p.editor IS NOT NULL AND p.state = 'current' AND p.published IS NOT NULL AND ",
            crate::may_see!(),
            " GROUP BY p.editor ORDER BY count(*) DESC, p.editor LIMIT $5"
        ))
        .bind(MOST_EDITORS)
        .rows()?;
    let ids: Vec<String> = rows.into_iter().map(|(id,)| id).collect();
    let names = Names::of(&ids)?;
    let mut people: Vec<PersonRef> = ids
        .iter()
        .filter(|id| *id != access.me())
        .map(|id| names.person(id))
        .collect();
    people.sort_by_key(|person| person.name.to_lowercase());
    Ok(people)
}
