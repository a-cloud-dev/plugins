use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::access::{Access, Role};
use crate::document::{PAGE_PREFIX, link_of};
use crate::language::{pick, refuse};
use crate::pages::{Look, Place, blank_if_missing, clean_title, insert, require_place};
use crate::tables::{NewPageLabel, PageLabel, WikiPage};
use crate::{attachments, blog, content, excerpts, index, restrictions, versions};

const MOST_COPIED: usize = 200;

#[data]
pub struct CopyInput {
    pub space: Id,
    #[serde(default)]
    pub parent: Option<Id>,
    #[serde(default)]
    pub children: bool,
    #[serde(default)]
    pub start: String,
    #[serde(default)]
    pub find: String,
    #[serde(default)]
    pub with: String,
}

impl CopyInput {
    fn renamed(&self, title: &str) -> String {
        let changed = match self.find.trim() {
            "" => title.to_owned(),
            find => title.replace(find, self.with.trim()),
        };
        let whole = format!("{} {}", self.start.trim(), changed.trim());
        let kept = match whole.trim() {
            "" => title,
            whole => whole,
        };
        kept.chars().take(250).collect()
    }

    fn first(&self, title: &str, german: bool) -> String {
        let renamed = self.renamed(title);
        if renamed != title {
            return renamed;
        }
        let prefix = pick(german, "Kopie von", "Copy of");
        format!("{prefix} {title}").chars().take(250).collect()
    }
}

struct Copied {
    source: WikiPage,
    made: WikiPage,
    title: String,
}

struct Twins(BTreeMap<i64, (Id, String, String)>);

impl Twins {
    fn of(all: &[Copied]) -> Self {
        let pairs = all.iter().map(|one| {
            let names = (one.made.id, one.source.title.clone(), one.title.clone());
            (one.source.id.get(), names)
        });
        Self(pairs.collect())
    }

    fn link(&self, node: &mut Value) {
        let Some(rest) = link_of(node).and_then(|href| href.strip_prefix(PAGE_PREFIX)) else {
            return;
        };
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        let (number, tail) = rest.split_at(end);
        let twin = number.parse().ok().and_then(|id: i64| self.0.get(&id));
        let Some((made, old, new)) = twin else {
            return;
        };
        let address = json!(format!("{PAGE_PREFIX}{made}{tail}"));
        if node["text"] == json!(old) {
            node["text"] = json!(new);
        }
        let marks = node["marks"].as_array_mut().into_iter().flatten();
        for mark in marks.filter(|mark| mark["type"] == "link") {
            mark["attrs"]["href"] = address.clone();
        }
    }

    fn block(&self, node: &mut Value) {
        let key = node["attrs"]["key"].as_str().unwrap_or_default();
        let page = crate::blocks::page_in(key);
        if let Some((made, _, _)) = page.and_then(|id| self.0.get(&id)) {
            let kind = key.split(':').next().unwrap_or_default();
            node["attrs"]["key"] = json!(format!("{kind}:{made}"));
        }
    }

    fn point(&self, node: &mut Value) {
        match node["type"].as_str() {
            Some("text") => self.link(node),
            Some("appBlock") => self.block(node),
            _ => {}
        }
        if let Some(children) = node.get_mut("content").and_then(Value::as_array_mut) {
            children.iter_mut().for_each(|child| self.point(child));
        }
    }
}

pub fn copy(access: &Access, id: Id, input: &CopyInput) -> Result<Id> {
    let source = access.page(id, Role::View)?.page;
    let place = Place {
        space: input.space,
        parent: input.parent,
    };
    require_place(access, place)?;
    let title = clean_title(&input.first(&source.title, access.german()))?;
    let all = lay_out(access, input, (source, place, title))?;
    let twins = Twins::of(&all);
    for one in &all {
        restrictions::carry(access, one.source.id, one.made.id, one.source.id == id)?;
        fill(access, one, &twins)?;
    }
    let made: Vec<Id> = all.iter().map(|one| one.made.id).collect();
    index::refresh(&made)?;
    crate::live::tree_changed(input.space)?;
    made.first().copied().ok_or_else(Error::not_found)
}

fn lay_out(
    access: &Access,
    input: &CopyInput,
    first: (WikiPage, Place, String),
) -> Result<Vec<Copied>> {
    let mut waiting = vec![first];
    let mut all = Vec::new();
    while let Some((source, place, title)) = waiting.pop() {
        if all.len() == MOST_COPIED {
            return Err(refuse(
                "At most 200 pages can be copied at once",
                "Höchstens 200 Seiten können auf einmal kopiert werden",
            ));
        }
        let look = Look {
            title: &title,
            emoji: &source.emoji,
        };
        let made = insert(access.me(), place, look)?;
        if input.children {
            let below = Place {
                space: place.space,
                parent: Some(made.id),
            };
            let children = readable_children(access, source.id)?;
            waiting.extend(children.into_iter().rev().map(|child| {
                let title = input.renamed(&child.title);
                (child, below, title)
            }));
        }
        all.push(Copied {
            source,
            made,
            title,
        });
    }
    Ok(all)
}

fn readable_children(access: &Access, page: Id) -> Result<Vec<WikiPage>> {
    let rows: Vec<(Id,)> = access
        .ask(crate::visible!(
            "SELECT p.id FROM wiki_page p WHERE p.parent = $5 AND p.state = 'current'
             AND p.published IS NOT NULL AND ",
            crate::may_see!(),
            " ORDER BY p.position, p.id LIMIT 500"
        ))
        .bind(page)
        .rows()?;
    rows.into_iter().map(|(id,)| WikiPage::get(id)).collect()
}

fn fill(access: &Access, one: &Copied, twins: &Twins) -> Result<()> {
    let Copied {
        source,
        made,
        title,
    } = one;
    let mut doc = blank_if_missing(content::published_doc(source)?);
    twins.point(&mut doc);
    let by = versions::Authors::only(access.me());
    versions::write(made, by, title, &doc, "")?;
    if source.is_post {
        blog::make(&WikiPage::get(made.id)?, Some(Timestamp::now()))?;
    }
    let cover = attachments::copy_all(source.id, made.id, &source.cover)?;
    statement("UPDATE wiki_page SET cover = $2, cover_at = $3 WHERE id = $1")
        .bind(made.id)
        .bind(cover)
        .bind(source.cover_at)
        .execute()?;
    if let Some(section) = excerpts::of(source.id)? {
        excerpts::put(made.id, &section)?;
    }
    let labels = PageLabel::query()
        .filter(PageLabel::PAGE.eq(source.id))
        .all()?;
    PageLabel::insert_all(labels.into_iter().map(|label| NewPageLabel {
        page: made.id,
        label: label.label,
    }))?;
    Ok(())
}
