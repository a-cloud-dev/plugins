use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::access::{Access, Role};
use crate::document::{children, text_of};
use crate::language::refuse;
use crate::tables::WikiPage;
use crate::{content, live, versions};

const MOST_SECTIONS: usize = 100;
const MOST_LETTERS: usize = 200;

#[derive(Table)]
pub struct PageExcerpt {
    pub id: Id,
    #[references(WikiPage, on_delete = cascade)]
    #[unique]
    pub page: Id,
    pub section: String,
}

#[data]
pub struct SectionInput {
    pub section: Option<String>,
}

#[data]
pub struct Sections {
    pub chosen: Option<String>,
    pub all: Vec<String>,
}

fn heading(node: &Value) -> Option<(u64, String)> {
    let is_heading = node["type"] == "heading";
    let text: String = text_of(node).trim().chars().take(MOST_LETTERS).collect();
    (is_heading && !text.is_empty()).then(|| (node["attrs"]["level"].as_u64().unwrap_or(1), text))
}

fn headings(doc: &Value) -> Vec<(&Value, String)> {
    let found = children(doc)
        .iter()
        .filter_map(|node| heading(node).map(|(_, text)| (node, text)));
    found.collect()
}

pub fn section(doc: &Value, name: &str) -> Option<Value> {
    let blocks = children(doc);
    let (from, level) = if name.is_empty() {
        (0, u64::MAX)
    } else {
        let mut found = blocks.iter().map(heading).enumerate();
        found.find_map(|(at, found)| {
            let (level, text) = found?;
            (text == name).then_some((at + 1, level))
        })?
    };
    let rest = blocks.iter().skip(from);
    let inside = rest.take_while(|node| heading(node).is_none_or(|(next, _)| next > level));
    let inside: Vec<Value> = inside.cloned().collect();
    Some(json!({"type": "doc", "content": inside}))
}

pub fn of(page: Id) -> Result<Option<String>> {
    let row: Option<(String,)> = statement("SELECT section FROM page_excerpt WHERE page = $1")
        .bind(page)
        .one()?;
    Ok(row.map(|(section,)| section))
}

pub fn put(page: Id, section: &str) -> Result<()> {
    statement(
        "INSERT INTO page_excerpt (page, section) VALUES ($1, $2)
         ON CONFLICT (page) DO UPDATE SET section = excluded.section",
    )
    .bind(page)
    .bind(section.to_owned())
    .execute()?;
    Ok(())
}

fn published(page: &WikiPage) -> Result<Value> {
    content::published_doc(page)?
        .ok_or_else(|| refuse("Publish the page first", "Veröffentliche die Seite zuerst"))
}

pub fn sections(access: &Access, page: Id) -> Result<Sections> {
    let found = access.editable(page)?;
    let doc = published(&found.page)?;
    let mut seen = BTreeSet::new();
    let all = headings(&doc).into_iter().map(|(_, text)| text);
    let all = all.filter(|text| seen.insert(text.clone()));
    Ok(Sections {
        chosen: of(page)?,
        all: all.take(MOST_SECTIONS).collect(),
    })
}

pub fn set(access: &Access, page: Id, input: &SectionInput) -> Result<()> {
    let found = access.editable(page)?;
    let Some(name) = &input.section else {
        statement("DELETE FROM page_excerpt WHERE page = $1")
            .bind(page)
            .execute()?;
        return live::text_changed(page);
    };
    if section(&published(&found.page)?, name).is_none() {
        return Err(refuse(
            "This heading is no longer on the page",
            "Diese Überschrift steht nicht mehr auf der Seite",
        ));
    }
    put(page, name)?;
    live::text_changed(page)
}

fn renamed(old: &Value, new: &Value, name: &str) -> Option<String> {
    let (before, after) = (headings(old), headings(new));
    if after.iter().any(|(_, text)| text == name) {
        return None;
    }
    let at = before.iter().position(|(_, text)| text == name)?;
    let id = &before[at].0["attrs"]["id"];
    let same = after
        .iter()
        .find(|(node, _)| !id.is_null() && node["attrs"]["id"] == *id);
    let there = after.get(at).filter(|_| before.len() == after.len());
    same.or(there).map(|(_, text)| text.clone())
}

pub fn follow(page: Id, last: i32, new: &Value) -> Result<()> {
    if last == 0 {
        return Ok(());
    }
    let Some(name) = of(page)?.filter(|name| !name.is_empty()) else {
        return Ok(());
    };
    let old = versions::find(page, last)?.doc.0;
    match renamed(&old, new, &name) {
        Some(name) => put(page, &name),
        None => Ok(()),
    }
}

pub fn offered(access: &Access, page: &WikiPage, most: i64) -> Result<Vec<(Id, String)>> {
    access
        .ask(crate::visible!(
            "SELECT p.id, p.title FROM page_excerpt e JOIN wiki_page p ON p.id = e.page
             JOIN space s ON s.id = p.space
             WHERE p.id <> $5 AND p.state = 'current' AND p.published IS NOT NULL
               AND s.archived_at IS NULL AND ",
            crate::may_see!(),
            " ORDER BY (p.space = $6) DESC, p.edited_at DESC, p.id LIMIT $7"
        ))
        .bind(page.id)
        .bind(page.space)
        .bind(most)
        .rows()
}

pub fn view(access: &Access, id: Id) -> Result<Option<(WikiPage, Value)>> {
    let Ok(found) = access.page(id, Role::View) else {
        return Ok(None);
    };
    let page = found.page;
    if page.state != "current" {
        return Ok(None);
    }
    let (Some(name), Some(doc)) = (of(id)?, content::published_doc(&page)?) else {
        return Ok(None);
    };
    Ok(section(&doc, &name).map(|doc| (page, doc)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(parts: &[(u64, &str)]) -> Value {
        let nodes = parts.iter().map(|(level, words)| {
            let kind = if *level == 0 { "paragraph" } else { "heading" };
            json!({"type": kind, "attrs": {"level": level}, "content": [{"type": "text", "text": words}]})
        });
        json!({"type": "doc", "content": nodes.collect::<Vec<_>>()})
    }

    fn words(doc: &Value, name: &str) -> Option<Vec<String>> {
        section(doc, name).map(|doc| children(&doc).iter().map(text_of).collect())
    }

    #[test]
    fn a_section_ends_at_the_next_heading_of_its_rank() {
        let doc = doc(&[
            (0, "a"),
            (1, "One"),
            (0, "b"),
            (2, "Deep"),
            (0, "c"),
            (1, "Two"),
        ]);
        assert_eq!(words(&doc, ""), Some(vec!["a".to_owned()]));
        let one = ["b", "Deep", "c"].map(str::to_owned).to_vec();
        assert_eq!(words(&doc, "One"), Some(one));
        assert_eq!(words(&doc, "Deep"), Some(vec!["c".to_owned()]));
        assert_eq!(words(&doc, "Two"), Some(Vec::new()));
        assert_eq!(words(&doc, "Three"), None);
    }

    #[test]
    fn a_heading_with_other_words_is_followed() {
        let old = doc(&[(1, "One"), (1, "Two")]);
        let other = doc(&[(1, "One"), (1, "Second")]);
        assert_eq!(renamed(&old, &other, "Two").as_deref(), Some("Second"));
        assert_eq!(renamed(&old, &old, "Two"), None);
        assert_eq!(renamed(&old, &doc(&[(1, "One")]), "Two"), None);
    }
}
