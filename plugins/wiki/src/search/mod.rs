use std::time::Duration;

use acloud::db::Statement;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::access::{Access, Role};
use crate::index;
use crate::inputs::Asked;
use crate::names::{Names, PersonRef};
use crate::tables::Space;
use crate::views::Backlink;

macro_rules! below {
    () => {
        "below AS (
             SELECT id FROM wiki_page WHERE parent = $5
             UNION ALL SELECT p.id FROM wiki_page p JOIN below ON p.parent = below.id)"
    };
}

macro_rules! on_page {
    () => {
        "p.state = 'current' AND p.published IS NOT NULL
         AND ($5::bigint IS NULL OR p.id IN (SELECT id FROM below))
         AND p.space IN (SELECT id FROM space WHERE archived_at IS NULL AND ($6::text IS NULL OR key = $6))
         AND ($7::jsonb IS NULL OR EXISTS (
             SELECT 1 FROM page_label l WHERE l.page = p.id AND l.label IN (SELECT jsonb_array_elements_text($7::jsonb))))
         AND "
    };
}

macro_rules! wanted {
    () => {
        concat!(
            on_page!(),
            "($8::jsonb IS NULL OR p.editor IN (SELECT jsonb_array_elements_text($8::jsonb)))
             AND ($9::timestamptz IS NULL OR p.edited_at >= $9)
             AND ($10::bool IS NULL OR p.is_post = $10) AND "
        )
    };
}

mod beside;

const MOST_CHOSEN: usize = 20;
const TERMS: usize = 6;
const FEW: usize = 10;
const OTHER_FORMS: u32 = 20;
const MOST_HITS: i64 = 50;
const MOST_REMARKS: i64 = 10;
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
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub under: String,
}

#[data]
pub struct Hit {
    pub id: Id,
    pub title: String,
    pub emoji: String,
    pub space: String,
    pub file: Option<String>,
    pub comment: Option<Id>,
    pub excerpt: String,
    pub editor: Option<String>,
    pub edited_at: Option<Timestamp>,
}

#[derive(Default)]
pub struct Results {
    pub hits: Vec<Hit>,
    pub few: bool,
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
    Option<String>,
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

pub fn search(access: &Access, filter: &Filter) -> Result<Results> {
    let words = terms(&filter.q);
    let has_filter = [
        &filter.space,
        &filter.label,
        &filter.author,
        &filter.days,
        &filter.kind,
        &filter.under,
    ]
    .iter()
    .any(|value| !value.trim().is_empty());
    if words.is_empty() && !(has_filter && filter.q.trim().is_empty()) {
        return Ok(Results::default());
    }
    if let Some(what) = beside::asked(&filter.kind) {
        let hits = beside::find(access, filter, &words, (what, MOST_HITS))?;
        return Ok(Results { hits, few: false });
    }
    let rows = if words.is_empty() {
        by_filter(access, filter)?
    } else {
        by_words(access, filter, &words)?
    };
    let few = !words.is_empty() && filter.titles.is_empty() && rows.len() < FEW;
    let mut hits = shown(rows)?;
    if few && filter.kind.is_empty() {
        for what in [beside::Beside::InFile, beside::Beside::Comment] {
            let more = beside::find(access, filter, &words, (what, MOST_REMARKS))?;
            hits.extend(more);
        }
    }
    Ok(Results { hits, few })
}

pub fn other_forms(access: &Access, filter: &Filter) -> Result<Vec<Hit>> {
    if terms(&filter.q).is_empty() || beside::asked(&filter.kind).is_some() {
        return Ok(Vec::new());
    }
    shown(by_forms(access, filter)?)
}

fn shown(rows: Vec<Row>) -> Result<Vec<Hit>> {
    let names = Names::of(rows.iter().filter_map(|row| row.6.as_ref()))?;
    let hits = rows.into_iter().map(|row| Hit {
        id: row.0,
        title: row.1,
        emoji: row.2,
        space: row.3,
        file: row.4,
        comment: None,
        excerpt: from_a_word(row.5),
        editor: row.6.map(|person| names.name(&person)),
        edited_at: row.7,
    });
    Ok(hits.collect())
}

fn from_a_word(cut: String) -> String {
    match cut.strip_prefix('…').and_then(|rest| rest.split_once(' ')) {
        Some((_, whole)) => format!("… {whole}"),
        None => cut,
    }
}

fn by_words(access: &Access, filter: &Filter, words: &[String]) -> Result<Vec<Row>> {
    let query = access.ask(crate::visible_with!(
        below!(),
        ", term AS MATERIALIZED (SELECT value, left(value, 1) AS first FROM jsonb_array_elements_text($11::jsonb) LIMIT 6),
         found AS MATERIALIZED (
             SELECT one.page, bool_or(one.titled) AS titled FROM (
                 SELECT w.page, w.titled, term.value
                 FROM term CROSS JOIN LATERAL (
                     SELECT page, titled FROM page_words
                     WHERE letter = term.first AND strpos(words, ' ' || term.value) > 0
                       AND (titled OR NOT $12) OFFSET 0) w
                 UNION ALL
                 SELECT a.page, FALSE, term.value
                 FROM term JOIN attachment a ON a.newest IS NULL AND a.deleted_at IS NULL AND strpos(lower(a.name), term.value) > 0 WHERE NOT $12) one
             GROUP BY one.page HAVING count(DISTINCT one.value) = jsonb_array_length($11::jsonb)),
         hit AS MATERIALIZED (
             SELECT p.id, p.title, p.emoji, p.space, p.editor, p.edited_at,
                 (CASE WHEN starts_with(lower(p.title), lower($13)) THEN 4 ELSE 0 END
                  + CASE WHEN f.titled THEN 2 ELSE 0 END)::int AS rank
             FROM found f CROSS JOIN LATERAL (SELECT * FROM wiki_page WHERE id = f.page OFFSET 0) p
             WHERE ",
        wanted!(),
        crate::may_see!(),
        " ORDER BY rank DESC, p.edited_at DESC, p.id LIMIT 50)
         SELECT h.id, h.title, h.emoji, s.name,
             CASE WHEN strpos(lower(t.body), $11::jsonb ->> 0) > 0 OR h.rank > 0 THEN NULL
                 ELSE (SELECT a.name FROM attachment a
                       WHERE a.page = h.id AND a.newest IS NULL AND a.deleted_at IS NULL AND strpos(lower(a.name), $11::jsonb ->> 0) > 0 LIMIT 1) END,
             CASE WHEN strpos(lower(t.body), $11::jsonb ->> 0) > 61 THEN '…' ELSE '' END ||
                 substr(t.body, greatest(strpos(lower(t.body), $11::jsonb ->> 0) - 60, 1), 220),
             h.editor, h.edited_at, h.rank
         FROM hit h JOIN space s ON s.id = h.space JOIN page_text t ON t.page = h.id
         ORDER BY h.rank DESC, h.edited_at DESC, h.id"
    ));
    narrowed(query, access, filter)
        .bind(Json(json!(words)))
        .bind(!filter.titles.is_empty())
        .bind(filter.q.trim().to_owned())
        .rows()
}

fn by_filter(access: &Access, filter: &Filter) -> Result<Vec<Row>> {
    let query = access.ask(crate::visible_with!(
        below!(),
        " SELECT p.id, p.title, p.emoji, s.name, NULL::text, p.excerpt, p.editor, p.edited_at, 0
          FROM wiki_page p JOIN space s ON s.id = p.space WHERE ",
        wanted!(),
        crate::may_see!(),
        " ORDER BY p.edited_at DESC, p.id LIMIT 50"
    ));
    narrowed(query, access, filter).rows()
}

fn by_forms(access: &Access, filter: &Filter) -> Result<Vec<Row>> {
    let about = known_space(filter)?;
    let ids: Vec<i64> = acloud::search::find(&filter.q, about.as_ref(), OTHER_FORMS)?
        .iter()
        .filter_map(|hit| hit.id.parse().ok())
        .collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let query = access.ask(crate::visible_with!(
        below!(),
        " SELECT p.id, p.title, p.emoji, s.name, NULL::text, p.excerpt, p.editor, p.edited_at, 0
          FROM jsonb_array_elements_text($11::jsonb) WITH ORDINALITY AS wanted(id, place)
          JOIN wiki_page p ON p.id = wanted.id::bigint JOIN space s ON s.id = p.space WHERE ",
        wanted!(),
        crate::may_see!(),
        " ORDER BY wanted.place LIMIT 50"
    ));
    narrowed(query, access, filter)
        .bind(Json(json!(ids)))
        .rows()
}

fn known_space(filter: &Filter) -> Result<Option<Subject>> {
    let Some(key) = present(&filter.space) else {
        return Ok(None);
    };
    let found = Space::query().filter(Space::KEY.eq(key)).first()?;
    Ok(found.map(|space| Subject::new("space", space.id)))
}

fn narrowed(query: Statement, access: &Access, filter: &Filter) -> Statement {
    on_pages(query, filter)
        .bind(authors(access, filter).map(Json))
        .bind(since(&filter.days))
        .bind(is_post(&filter.kind))
}

fn on_pages(query: Statement, filter: &Filter) -> Statement {
    query
        .bind(filter.under.parse::<i64>().ok())
        .bind(present(&filter.space))
        .bind(chosen(&filter.label).map(Json))
}

pub fn place(access: &Access, filter: &Filter) -> Option<Backlink> {
    let id = filter.under.parse::<i64>().ok()?;
    let page = access.page(id.into(), Role::View).ok()?.page;
    Some(Backlink {
        id: page.id,
        title: page.title,
    })
}

fn chosen(text: &str) -> Option<Vec<String>> {
    let all: Vec<String> = text.split(',').filter_map(present).collect();
    (!all.is_empty()).then(|| all.into_iter().take(MOST_CHOSEN).collect())
}

fn authors(access: &Access, filter: &Filter) -> Option<Vec<String>> {
    let mut people = chosen(&filter.author)?;
    for person in people.iter_mut().filter(|person| *person == "me") {
        access.me().clone_into(person);
    }
    Some(people)
}

fn is_post(kind: &str) -> Option<bool> {
    match kind {
        "post" => Some(true),
        "page" => Some(false),
        _ => None,
    }
}

pub fn by_title(access: &Access, asked: &Asked) -> Result<Vec<Found>> {
    let query: String = asked.q.trim().to_lowercase().chars().take(200).collect();
    let rows: Vec<(Id, String, String, Id)> = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, s.name, s.id FROM wiki_page p JOIN space s ON s.id = p.space
             WHERE p.state = 'current' AND s.archived_at IS NULL AND p.published IS NOT NULL
               AND strpos(lower(p.title), $5) > 0 AND ",
            crate::may_see!(),
            "
             ORDER BY lower(p.title) = $5 DESC, s.id IS NOT DISTINCT FROM $6 DESC,
               starts_with(lower(p.title), $5) DESC, p.edited_at DESC, p.id LIMIT 50"
        ))
        .bind(query)
        .bind(asked.near.parse::<i64>().ok())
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

#[cfg(test)]
mod tests {
    use super::from_a_word;

    #[test]
    fn an_excerpt_starts_with_a_whole_word() {
        assert_eq!(from_a_word("…nch the ship".to_owned()), "… the ship");
        assert_eq!(from_a_word("The ship".to_owned()), "The ship");
        assert_eq!(from_a_word("…ship".to_owned()), "…ship");
    }
}
