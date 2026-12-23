use std::collections::BTreeSet;

use acloud::prelude::*;
use acloud::serde_json::{Value, json, to_string};

use crate::access::{Access, Role};
use crate::blocks::{self, app, h, key_of, link, p};
use crate::content;
use crate::document::{self, PAGE_PREFIX};
use crate::home;
use crate::language::pick;
use crate::social;
use crate::tables::{Space, WikiPage};
use crate::tasks::{self, TaskFilter};
use crate::tree;

const MOST_BLOCKS: usize = 25;
const MOST_LINKS: i64 = 50;
const MOST_RECENT: i64 = 10;
const MOST_BYTES: usize = 150 * 1024;
const MOST_OFFERED: usize = 10;
const MOST_PAGES: usize = 20;

#[data]
pub struct FillLink {
    pub title: String,
    pub path: String,
    pub note: String,
}

#[data]
pub struct Fill {
    pub key: String,
    pub name: String,
    pub links: Vec<FillLink>,
    pub doc: Option<Value>,
    pub is_there: bool,
}

#[data]
pub struct KeysInput {
    pub keys: String,
}

#[data]
pub struct Offer {
    pub key: String,
    pub name: String,
}

struct Filler<'a> {
    access: &'a Access,
    page: &'a WikiPage,
    room: usize,
}

pub fn label_key(label: &str) -> String {
    let mut key = "label:".to_owned();
    for c in label.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-') {
            key.push(c);
        } else {
            key.push_str(&format!(":{:x}:", u32::from(c)));
        }
    }
    key
}

fn label_of(rest: &str) -> String {
    let parts = rest.split(':').enumerate();
    let read = parts.map(|(at, part)| {
        if at % 2 == 0 {
            return part.to_owned();
        }
        let sign = u32::from_str_radix(part, 16).ok().and_then(char::from_u32);
        sign.map_or_else(String::new, String::from)
    });
    read.collect()
}

fn readable(node: &mut Value) {
    if node["type"] == "image" {
        let name = node["attrs"]["alt"].as_str().unwrap_or_default();
        let name = if name.is_empty() { "…" } else { name };
        *node = json!({"type": "text", "text": format!("[{name}]"), "marks": [{"type": "italic"}]});
        return;
    }
    if let Some(inside) = node.get_mut("content").and_then(Value::as_array_mut) {
        inside.retain(|child| child["type"] != "toc" && key_of(child).is_none());
        inside.iter_mut().for_each(readable);
    }
}

fn titled(emoji: &str, title: &str) -> String {
    format!("{emoji} {title}").trim().to_owned()
}

impl Filler<'_> {
    fn include(&mut self, key: &str, id: Id) -> Result<Fill> {
        let mut fill = Fill::of(key, "");
        let Ok(found) = self.access.page(id, Role::View) else {
            fill.is_there = false;
            return Ok(fill);
        };
        let page = found.page;
        if page.published.is_none() || page.state != "current" || page.id == self.page.id {
            fill.is_there = false;
            return Ok(fill);
        }
        fill.name = titled(&page.emoji, &page.title);
        fill.links.push(FillLink {
            title: fill.name.clone(),
            path: format!("/pages/{id}"),
            note: String::new(),
        });
        let doc = content::published_doc(&page)?.map(|mut doc| {
            readable(&mut doc);
            doc
        });
        let size = to_string(&doc)?.len();
        if size <= self.room {
            self.room -= size;
            fill.doc = doc.filter(|doc| !document::children(doc).is_empty());
        }
        Ok(fill)
    }

    fn tasks(&self, key: &str, who: &str) -> Result<Fill> {
        let space = Space::get(self.page.space)?.key;
        let filter = TaskFilter {
            who: who.to_owned(),
            space: if who.is_empty() { String::new() } else { space },
            ..TaskFilter::default()
        };
        let mut fill = Fill::of(key, "");
        let found = tasks::list(self.access, &filter, MOST_LINKS)?;
        fill.links = found
            .into_iter()
            .map(|task| {
                let person = task.person.filter(|_| !who.is_empty()).map(|one| one.name);
                let notes = [Some(task.title), person, task.due];
                let notes: Vec<String> = notes.into_iter().flatten().collect();
                FillLink {
                    title: if task.text.is_empty() {
                        "…".to_owned()
                    } else {
                        task.text
                    },
                    path: format!("/pages/{}", task.page),
                    note: notes.join(" · "),
                }
            })
            .collect();
        Ok(fill)
    }

    fn children(&self, key: &str) -> Result<Fill> {
        let mut fill = Fill::of(key, "");
        let space = Space::get(self.page.space)?;
        let above = Some(self.page.id).filter(|id| space.home_page != Some(id.get()));
        let found = tree::children(self.access, space.id, above)?;
        let found = found
            .into_iter()
            .filter(|node| node.published && node.id != self.page.id);
        let links = found.map(|node| FillLink {
            title: titled(&node.emoji, &node.title),
            path: format!("/pages/{}", node.id),
            note: String::new(),
        });
        fill.links = links.take(MOST_LINKS as usize).collect();
        Ok(fill)
    }

    fn recent(&self, key: &str) -> Result<Fill> {
        let mut fill = Fill::of(key, "");
        let found = home::changed(self.access, self.page.space, self.page.id, MOST_RECENT)?;
        let links = found.into_iter().map(|page| FillLink {
            title: titled(&page.emoji, &page.title),
            path: format!("/pages/{}", page.id),
            note: page.editor.unwrap_or_default(),
        });
        fill.links = links.collect();
        Ok(fill)
    }

    fn labelled(&self, key: &str, label: String) -> Result<Fill> {
        let mut fill = Fill::of(key, &label);
        let rows: Vec<(Id, String, String, String)> = self
            .access
            .ask(crate::visible!(
                "SELECT p.id, p.title, p.emoji, s.name FROM page_label l
                 JOIN wiki_page p ON p.id = l.page JOIN space s ON s.id = p.space
                 WHERE l.label = $5 AND p.id <> $6 AND p.state = 'current' AND p.published IS NOT NULL
                   AND s.archived_at IS NULL AND ",
                crate::may_see!(),
                " ORDER BY lower(p.title), p.id LIMIT $7"
            ))
            .bind(label)
            .bind(self.page.id)
            .bind(MOST_LINKS)
            .rows()?;
        let links = rows.into_iter().map(|(id, title, emoji, space)| FillLink {
            title: titled(&emoji, &title),
            path: format!("/pages/{id}"),
            note: space,
        });
        fill.links = links.collect();
        Ok(fill)
    }

    fn fill(&mut self, key: &str) -> Result<Option<Fill>> {
        let (kind, rest) = key.split_once(':').unwrap_or((key, ""));
        let fill = match (kind, rest) {
            ("children", "") => self.children(key)?,
            ("tasks", "") => self.tasks(key, "all")?,
            ("mine", "") => self.tasks(key, "")?,
            ("recent", "") => self.recent(key)?,
            ("label", rest) if !rest.is_empty() => self.labelled(key, label_of(rest))?,
            ("include", id) => match id.parse::<i64>() {
                Ok(id) => self.include(key, Id::from(id))?,
                Err(_) => return Ok(None),
            },
            _ => return Ok(None),
        };
        Ok(Some(fill))
    }
}

impl Fill {
    fn of(key: &str, name: &str) -> Self {
        Self {
            key: key.to_owned(),
            name: name.to_owned(),
            links: Vec::new(),
            doc: None,
            is_there: true,
        }
    }
}

pub fn of(access: &Access, page: &WikiPage, keys: &BTreeSet<String>) -> Result<Vec<Fill>> {
    let mut filler = Filler {
        access,
        page,
        room: MOST_BYTES,
    };
    let mut out = Vec::new();
    for key in keys.iter().take(MOST_BLOCKS) {
        out.extend(filler.fill(key)?);
    }
    Ok(out)
}

pub fn asked(access: &Access, page: Id, keys: &str) -> Result<Vec<Fill>> {
    let found = access.page(page, Role::View)?;
    let keys = keys.split(',').map(str::to_owned).collect();
    of(access, &found.page, &keys)
}

pub fn offers(access: &Access, page: &WikiPage) -> Result<Vec<Offer>> {
    let labels = social::known_labels(access, Some(page.space))?;
    let labels = labels.into_iter().map(|label| Offer {
        key: label_key(&label),
        name: label,
    });
    let labels = labels.filter(|one| blocks::is_key(&one.key));
    let visited = home::visited(access, MOST_OFFERED as i64)?;
    let changed = home::changed(access, page.space, page.id, MOST_PAGES as i64)?;
    let mut seen = BTreeSet::from([page.id]);
    let pages = visited.into_iter().chain(changed);
    let pages = pages.filter(|one| seen.insert(one.id)).map(|one| Offer {
        key: format!("include:{}", one.id),
        name: one.title,
    });
    let pages = pages.take(MOST_PAGES);
    Ok(labels.take(MOST_OFFERED).chain(pages).collect())
}

pub fn words(key: &str, german: bool) -> String {
    let (kind, rest) = key.split_once(':').unwrap_or((key, ""));
    match kind {
        "children" => pick(german, "Unterseiten", "Child pages").to_owned(),
        "tasks" => pick(german, "Offene Aufgaben", "Open tasks").to_owned(),
        "mine" => pick(german, "Meine offenen Aufgaben", "My open tasks").to_owned(),
        "recent" => pick(german, "Zuletzt geändert", "Recently changed").to_owned(),
        "label" => format!("#{}", label_of(rest)),
        _ => String::new(),
    }
}

type Swap<'a> = dyn FnMut(&str) -> Result<Vec<Value>> + 'a;

fn swap(node: &mut Value, with: &mut Swap) -> Result<()> {
    let Some(inside) = node.get_mut("content").and_then(Value::as_array_mut) else {
        return Ok(());
    };
    let mut kept = Vec::with_capacity(inside.len());
    for mut child in inside.drain(..) {
        match key_of(&child) {
            Some(key) => kept.extend(with(key)?),
            None => {
                swap(&mut child, with)?;
                kept.push(child);
            }
        }
    }
    *inside = kept;
    Ok(())
}

pub fn named(mut doc: Value, german: bool) -> Result<Value> {
    swap(&mut doc, &mut |key| Ok(vec![p(&words(key, german))]))?;
    Ok(doc)
}

fn linked(title: &str, path: &str, note: &str) -> Value {
    let page = path.trim_start_matches("/pages/");
    let mut line = vec![link(title, &format!("{PAGE_PREFIX}{page}"))];
    if !note.is_empty() {
        line.push(json!({"type": "text", "text": format!(" · {note}")}));
    }
    json!({"type": "paragraph", "content": line})
}

pub fn written(access: &Access, page: &WikiPage, mut doc: Value) -> Result<Value> {
    let mut filler = Filler {
        access,
        page,
        room: MOST_BYTES,
    };
    let german = access.german();
    swap(&mut doc, &mut |key| {
        let Some(fill) = filler.fill(key)?.filter(|fill| fill.is_there) else {
            return Ok(vec![p(&words(key, german))]);
        };
        if key.starts_with("include:") {
            let text = fill.doc.as_ref().map_or(&[][..], document::children);
            let head = fill
                .links
                .iter()
                .map(|one| linked(&one.title, &one.path, ""));
            return Ok(head.chain(text.iter().cloned()).collect());
        }
        let lines = fill.links.iter().map(|one| {
            let mut line = linked(&one.title, &one.path, &one.note);
            line["attrs"] = json!({"list": {"level": 0, "kind": "bullet", "text": "•"}});
            line
        });
        Ok([h(3, &words(key, german))]
            .into_iter()
            .chain(lines)
            .collect())
    })?;
    Ok(doc)
}

pub fn portable(access: &Access, mut doc: Value) -> Result<Value> {
    let german = access.german();
    swap(&mut doc, &mut |key| {
        let Some(id) = key.strip_prefix("include:") else {
            let mut block = app(key);
            block["attrs"]["label"] = json!(words(key, german));
            return Ok(vec![block]);
        };
        let found = id
            .parse()
            .map(|id: i64| access.page(Id::from(id), Role::View));
        let Ok(Ok(found)) = found else {
            return Ok(Vec::new());
        };
        Ok(vec![linked(&found.page.title, &format!("/pages/{id}"), "")])
    })?;
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_keeps_its_signs_in_a_key() {
        for label in ["crane", "küche oben", "ünü", "a:b"] {
            let key = label_key(label);
            let rest = key.strip_prefix("label:").unwrap_or_default();
            assert_eq!(label_of(rest), label);
            assert!(
                key.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_:.-".contains(&b))
            );
        }
    }
}
