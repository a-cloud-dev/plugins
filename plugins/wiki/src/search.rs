use std::time::Duration;

use acloud::prelude::*;

use crate::access::Access;
use crate::index;
use crate::names::Names;

const MOST_HITS: i64 = 50;
const TERMS: usize = 6;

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

fn by_words(access: &Access, filter: &Filter, words: &[String]) -> Result<Vec<Row>> {
    let term = |at: usize| words.get(at).cloned();
    access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, s.name,
                substr(t.body, greatest(strpos(lower(t.body), $5) - 60, 1), 220), p.editor, p.edited_at,
                (CASE WHEN starts_with(lower(p.title), lower($15)) THEN 4 ELSE 0 END
                 + CASE WHEN t.title_words ?| (SELECT array_agg(text) FROM word WHERE starts_with(text, $5)) THEN 2 ELSE 0 END)::int AS rank
             FROM page_text t JOIN wiki_page p ON p.id = t.page JOIN space s ON s.id = p.space
             WHERE t.words ?| (SELECT array_agg(text) FROM word WHERE starts_with(text, $5))
               AND ($6::text IS NULL OR t.words ?| (SELECT array_agg(text) FROM word WHERE starts_with(text, $6)))
               AND ($7::text IS NULL OR t.words ?| (SELECT array_agg(text) FROM word WHERE starts_with(text, $7)))
               AND ($8::text IS NULL OR t.words ?| (SELECT array_agg(text) FROM word WHERE starts_with(text, $8)))
               AND ($9::text IS NULL OR t.words ?| (SELECT array_agg(text) FROM word WHERE starts_with(text, $9)))
               AND ($10::text IS NULL OR t.words ?| (SELECT array_agg(text) FROM word WHERE starts_with(text, $10)))
               AND p.state = 'current' AND s.archived_at IS NULL AND p.published IS NOT NULL
               AND ($11::text IS NULL OR s.key = $11)
               AND ($12::text IS NULL OR EXISTS (SELECT 1 FROM page_label l WHERE l.page = p.id AND l.label = $12))
               AND ($13::text IS NULL OR p.editor = $13)
               AND ($14::timestamptz IS NULL OR p.edited_at >= $14) AND ",
            crate::may_see!(),
            " ORDER BY rank DESC, p.edited_at DESC, p.id LIMIT $16"
        ))
        .bind(term(0).unwrap_or_default())
        .bind(term(1))
        .bind(term(2))
        .bind(term(3))
        .bind(term(4))
        .bind(term(5))
        .bind(present(&filter.space))
        .bind(present(&filter.label))
        .bind(author(access, filter))
        .bind(since(&filter.days))
        .bind(filter.q.trim().to_owned())
        .bind(MOST_HITS)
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
