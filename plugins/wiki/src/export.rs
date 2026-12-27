use std::time::Duration;

use acloud::blobs::{self, Blob};
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::{Access, Role};
use crate::embed::{self, Budget};
use crate::jobs::FileWork;
use crate::jobs::work::RELEASE_FILES;
use crate::markup::escape;
use crate::tables::{Space, WikiPage};
use crate::{content, fills, html, markdown, paper::Paper};

const MOST_PAGES: i64 = 200;
const KEPT: Duration = Duration::from_secs(3900);

pub struct Export {
    pub markdown: Blob,
    pub html: Blob,
    pub word: Blob,
    pub pages: usize,
}

struct Part {
    page: Id,
    title: String,
    depth: i32,
    doc: Value,
}

fn file_name(title: &str) -> String {
    let clean: String = title
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .take(80)
        .collect();
    match clean.trim() {
        "" => "wiki".to_owned(),
        name => name.to_owned(),
    }
}

fn word(name: &str, title: &str, language: &str, parts: &[Part]) -> Result<Blob> {
    let titles: Vec<&str> = parts.iter().map(|part| part.title.as_str()).collect();
    let mut paper = Paper::new(&format!("{name}.docx"), &titles)?;
    for (at, part) in parts.iter().enumerate() {
        paper.add(at, part.page, &part.title, &part.doc)?;
    }
    paper.finish(title, language)
}

fn store(access: &Access, title: &str, parts: &[Part]) -> Result<Export> {
    let mut text = String::new();
    let mut body = String::new();
    let mut budget = Budget::default();
    for part in parts {
        let level = usize::try_from(part.depth.clamp(0, 5))? + 1;
        text.push_str(&format!(
            "{} {}\n\n{}\n",
            "#".repeat(level),
            part.title,
            markdown::write(&part.doc)
        ));
        body.push_str(&format!(
            "<section><h1>{}</h1>{}</section>",
            escape(&part.title),
            html::write(&embed::pictures(part.page, part.doc.clone(), &mut budget)?)
        ));
    }
    let name = file_name(title);
    let language = if access.german() { "de" } else { "en" };
    let page = html::page(title, language, &body);
    let markdown = blobs::store(&format!("{name}.md"), "text/markdown", text.as_bytes())?;
    let html = blobs::store(&format!("{name}.html"), "text/html", page.as_bytes())?;
    let word = word(&name, title, language, parts)?;
    let files = [&markdown, &html, &word];
    files.iter().try_for_each(|file| file.keep())?;
    let files = files.iter().map(|file| file.id.clone()).collect();
    RELEASE_FILES
        .at(Timestamp::now().plus(KEPT))
        .enqueue(&FileWork { files })?;
    Ok(Export {
        markdown,
        html,
        word,
        pages: parts.len(),
    })
}

pub fn page(access: &Access, page: &WikiPage) -> Result<Export> {
    let part = Part {
        page: page.id,
        title: page.title.clone(),
        depth: 0,
        doc: fills::written(access, page, content::shown_doc(access, page)?)?,
    };
    store(access, &page.title, &[part])
}

pub fn space(access: &Access, space: &Space, part: i64) -> Result<(Export, i64)> {
    access.require_space(space.id, Role::View)?;
    let rows: Vec<(Id, String, i32, i64)> = access
        .ask(crate::visible_with!(
            "tree AS (
                 SELECT id, 0 AS depth, ARRAY[is_post::int::bigint, position, id] AS path FROM wiki_page
                 WHERE space = $5 AND parent IS NULL AND state = 'current'
                 UNION ALL
                 SELECT c.id, tree.depth + 1, tree.path || ARRAY[c.position, c.id]
                 FROM wiki_page c JOIN tree ON c.parent = tree.id WHERE c.state = 'current')
             SELECT p.id, p.title, tree.depth, count(*) OVER () FROM tree JOIN wiki_page p ON p.id = tree.id
             WHERE p.published IS NOT NULL AND ",
            crate::may_see!(),
            " ORDER BY tree.path LIMIT $6 OFFSET $7"
        ))
        .bind(space.id)
        .bind(MOST_PAGES)
        .bind((part - 1) * MOST_PAGES)
        .rows()?;
    let total = rows.first().map_or(0, |row| row.3);
    let mut parts = Vec::with_capacity(rows.len());
    for (id, title, depth, _) in rows {
        let page = WikiPage::get(id)?;
        let doc = content::published_doc(&page)?.unwrap_or_default();
        parts.push(Part {
            page: id,
            title,
            depth,
            doc: fills::written(access, &page, doc)?,
        });
    }
    let count = ((total + MOST_PAGES - 1) / MOST_PAGES).max(1);
    let name = if count > 1 {
        format!("{} {part}", space.name)
    } else {
        space.name.clone()
    };
    Ok((store(access, &name, &parts)?, count))
}
