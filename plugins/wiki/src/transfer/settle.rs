use std::collections::{BTreeMap, BTreeSet};

use acloud::blobs;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::archive::Archive;
use super::load::{Heavy, Load, ONE_LOAD};
use super::paths::{joined, last, media_type};
use super::remarks::name_of;
use crate::blocks::{key_in, renew};
use crate::document::{PAGE_PREFIX, UPLOAD, link_of};
use crate::webpage::{FILE, PAGE, PERSON_LINK, TITLE};
use crate::{attachments, pixels};

#[data]
#[derive(Clone, Default)]
pub struct FileHint {
    pub name: String,
    pub media_type: String,
    pub path: String,
}

pub struct Asked<'a> {
    pub transfer: Id,
    pub page: Id,
    pub person: &'a str,
    pub source: &'a str,
    pub hints: &'a [FileHint],
    pub files: &'a [(String, String)],
    pub people: &'a BTreeMap<String, String>,
    pub load: &'a Load,
    pub held: &'a BTreeMap<String, Option<Shown>>,
}

pub enum Settled {
    Missing(BTreeSet<String>),
    Waits(Heavy),
}

#[derive(Clone)]
pub struct Shown {
    pub blob: String,
    pub pixels: Option<(u32, u32)>,
}

#[derive(Default)]
struct Known {
    pages: BTreeMap<String, Id>,
    files: BTreeMap<String, Option<Shown>>,
    lost: BTreeSet<String>,
}

pub fn is_far(address: &str) -> bool {
    ["https://", "http://", "mailto:"]
        .iter()
        .any(|start| address.starts_with(start))
}

fn number_of(address: &str) -> Option<String> {
    let (_, rest) = address.split_once("pageId=")?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    (!digits.is_empty()).then_some(digits)
}

impl Asked<'_> {
    fn path(&self, address: &str) -> String {
        let plain = address
            .strip_prefix(PAGE)
            .or_else(|| address.strip_prefix(FILE))
            .unwrap_or(address);
        if let Some(hint) = self.hints.iter().find(|hint| hint.name == plain) {
            return hint.path.clone();
        }
        joined(self.source, plain)
    }

    fn key(&self, address: &str) -> String {
        match address.strip_prefix(TITLE) {
            Some(title) => title.to_owned(),
            None => number_of(address).unwrap_or_else(|| self.path(address)),
        }
    }

    fn pages(&self, addresses: &BTreeSet<String>) -> Result<BTreeMap<String, Id>> {
        let wanted: Vec<String> = addresses.iter().map(|one| self.key(one)).collect();
        if wanted.is_empty() {
            return Ok(BTreeMap::new());
        }
        let rows: Vec<(String, String, String, Id)> = statement(
            "WITH wanted AS (SELECT jsonb_array_elements_text($2) AS name)
             SELECT place, source, title, page FROM transfer_item
             WHERE transfer = $1 AND page IS NOT NULL
               AND (place IN (SELECT name FROM wanted) OR source IN (SELECT name FROM wanted)
                    OR title IN (SELECT name FROM wanted))
             ORDER BY position DESC LIMIT 5000",
        )
        .bind(self.transfer)
        .bind(super::json_list(&wanted))
        .rows()?;
        let mut found = BTreeMap::new();
        for (place, source, title, page) in rows {
            found.insert(format!("{TITLE}{title}"), page);
            found.insert(place, page);
            found.insert(source, page);
        }
        Ok(found)
    }

    fn told<'a>(&'a self, path: &'a str) -> (&'a str, &'a str) {
        let hint = self.hints.iter().find(|hint| hint.path == path);
        let told = self
            .files
            .iter()
            .find(|(address, name)| !name.is_empty() && joined(self.source, address) == path);
        let name = hint
            .map(|hint| hint.name.as_str())
            .or(told.map(|(_, name)| name.as_str()))
            .unwrap_or_else(|| last(path));
        let kind = hint
            .map(|hint| hint.media_type.as_str())
            .filter(|kind| kind.contains('/') && kind.len() < 127 && !kind.contains(';'))
            .unwrap_or_else(|| media_type(if name.contains('.') { name } else { path }));
        (name, kind)
    }

    fn heavy(&self, archive: &Archive, paths: &[String]) -> Option<Heavy> {
        let mut sum = 0;
        for path in paths.iter().filter(|path| self.load.of(path).is_none()) {
            sum += archive.size(path);
            if sum > ONE_LOAD {
                let (name, kind) = self.told(path);
                return Some(Heavy::new(path, name, kind));
            }
        }
        None
    }

    fn attach(&self, archive: &mut Archive, path: &str, known: &mut Known) -> Result<()> {
        let (name, kind) = self.told(path);
        let blob = match self.load.of(path) {
            Some(ready) => ready.blob.as_deref().map(blobs::get).transpose()?,
            None => archive.blob(path, name, kind, ONE_LOAD)?,
        };
        let made = match &blob {
            Some(blob) => attachments::keep(self.page, self.person, blob).ok(),
            None => None,
        };
        if made.is_none() {
            known.lost.insert(name.to_owned());
        }
        let shown = made.filter(|one| attachments::is_picture(&one.media_type));
        let shown = shown.map(|one| Shown {
            blob: one.blob,
            pixels: blob.as_ref().and_then(pixels::of),
        });
        known.files.insert(path.to_owned(), shown);
        Ok(())
    }

    fn paths(&self, archive: &Archive, named: &BTreeSet<String>, known: &Known) -> Vec<String> {
        let told = self.files.iter().map(|(path, _)| path);
        let mut paths: BTreeSet<String> = named
            .iter()
            .chain(told)
            .filter(|address| !address.starts_with(TITLE) && !is_far(address))
            .map(|address| self.path(address))
            .collect();
        paths.extend(self.hints.iter().map(|hint| hint.path.clone()));
        paths.retain(|path| !known.pages.contains_key(path) && archive.has(path));
        paths.into_iter().collect()
    }
}

fn collect(node: &Value, links: &mut BTreeSet<String>, pictures: &mut BTreeSet<String>) {
    links.extend(
        link_of(node)
            .filter(|href| !href.starts_with(PERSON_LINK))
            .filter(|href| !is_far(href) || href.contains("pageId="))
            .map(str::to_owned),
    );
    if node["type"] == "image" {
        pictures.extend(node["attrs"]["src"].as_str().map(str::to_owned));
    }
    for child in crate::document::children(node) {
        collect(child, links, pictures);
    }
}

fn unlink(node: &mut Value) {
    if let Some(marks) = node.get_mut("marks").and_then(Value::as_array_mut) {
        marks.retain(|mark| mark["type"] != "link");
        if marks.is_empty()
            && let Some(node) = node.as_object_mut()
        {
            node.remove("marks");
        }
    }
}

fn set_link(node: &mut Value, address: &str) {
    let marks = node.get_mut("marks").and_then(Value::as_array_mut);
    for mark in marks.into_iter().flatten() {
        if mark["type"] == "link" {
            mark["attrs"] = json!({"href": address});
        }
    }
}

struct Settler<'a, 'b> {
    asked: Option<&'a Asked<'b>>,
    known: Known,
    missing: BTreeSet<String>,
}

impl Settler<'_, '_> {
    fn page_of(&self, address: &str) -> Option<Id> {
        let asked = self.asked?;
        let key = match address.strip_prefix(TITLE) {
            Some(_) => address.to_owned(),
            None => asked.key(address),
        };
        self.known.pages.get(&key).copied()
    }

    fn settle(&mut self, blocks: &mut [Value]) {
        for block in blocks {
            self.walk(block);
            renew(block);
        }
    }

    fn walk(&mut self, node: &mut Value) {
        if let Some(address) = link_of(node).map(str::to_owned) {
            if let Some(person) = address.strip_prefix(PERSON_LINK) {
                let name = self.asked.map(|asked| name_of(asked.people, person));
                let name = name.filter(|name| !name.is_empty());
                node["text"] = json!(format!("@{}", name.as_deref().unwrap_or("…")));
            }
            let is_own = self.asked.is_none() && address.starts_with('/');
            match self.page_of(&address) {
                Some(page) => set_link(node, &format!("{PAGE_PREFIX}{page}")),
                None if is_far(&address) || key_in(&address).is_some() || is_own => {}
                None => unlink(node),
            }
        }
        if node["type"] == "image" {
            self.picture(node);
        }
        if let Some(children) = node.get_mut("content").and_then(Value::as_array_mut) {
            children.iter_mut().for_each(|child| self.walk(child));
        }
    }

    fn picture(&mut self, node: &mut Value) {
        let source = node["attrs"]["src"].as_str().unwrap_or_default().to_owned();
        let name = node["attrs"]["alt"].as_str().unwrap_or_default().to_owned();
        let path = match self.asked {
            Some(asked) => asked.path(&source),
            None => source.clone(),
        };
        let blob = self.known.files.get(&path).cloned().flatten();
        if let Some(Shown { blob, pixels }) = blob {
            let told = node["attrs"]["width"].as_u64();
            let told = told.and_then(|width| u32::try_from(width).ok());
            node["attrs"] = json!({"src": format!("{UPLOAD}{blob}"), "alt": name});
            if let Some(pixels) = pixels {
                let (width, height) = pixels::fitted(pixels, told);
                node["attrs"]["width"] = json!(width);
                node["attrs"]["height"] = json!(height);
            }
            return;
        }
        let shown = if name.is_empty() {
            last(&source)
        } else {
            &name
        };
        let shown = if shown.is_empty() { "…" } else { shown };
        if is_far(&source) {
            *node = json!({"type": "text", "text": shown,
                "marks": [{"type": "link", "attrs": {"href": source}}]});
            return;
        }
        self.missing.insert(shown.to_owned());
        *node = json!({"type": "text", "text": shown, "marks": [{"type": "italic"}]});
    }
}

pub fn alone(blocks: &mut [Value]) {
    settle_with(blocks, BTreeMap::new());
}

pub fn settle_with(blocks: &mut [Value], files: BTreeMap<String, Option<Shown>>) {
    let mut settler = Settler {
        asked: None,
        known: Known {
            files,
            ..Known::default()
        },
        missing: BTreeSet::new(),
    };
    settler.settle(blocks);
}

pub fn settle(
    asked: &Asked,
    blocks: &mut [Value],
    archive: Option<&mut Archive>,
) -> Result<Settled> {
    let mut links = BTreeSet::new();
    let mut pictures = BTreeSet::new();
    for block in blocks.iter() {
        collect(block, &mut links, &mut pictures);
    }
    let mut known = Known {
        pages: asked.pages(&links)?,
        files: asked.held.clone(),
        ..Known::default()
    };
    if let Some(archive) = archive {
        links.append(&mut pictures);
        let paths = asked.paths(archive, &links, &known);
        if let Some(heavy) = asked.heavy(archive, &paths) {
            return Ok(Settled::Waits(heavy));
        }
        for path in paths {
            asked.attach(archive, &path, &mut known)?;
        }
    }
    let mut settler = Settler {
        asked: Some(asked),
        missing: std::mem::take(&mut known.lost),
        known,
    };
    settler.settle(blocks);
    Ok(Settled::Missing(settler.missing))
}
