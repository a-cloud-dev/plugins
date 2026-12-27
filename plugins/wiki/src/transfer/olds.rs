use std::collections::BTreeMap;

use acloud::prelude::*;
use acloud::serde_json::{Value, from_value, json, to_string};

use super::Problem;
use super::entities::Object;
use super::incoming::text_at;
use super::load::Load;
use super::remarks::name_of;
use super::settle::{Asked, FileHint, Shown, settle};
use crate::blocks::document;
use crate::tables::{Transfer, WikiPage};
use crate::versions::{self, Old};
use crate::{attachments, document as doc, shape, webpage};

const MOST_ON_A_PAGE: usize = 20;
const MOST_IN_ALL: usize = 50_000;
const MOST_TEXT: usize = 1024 * 1024;
const MOST_DOC: usize = 180 * 1024;

#[data]
#[derive(Clone, Default)]
pub struct OldFact {
    #[serde(default)]
    id: String,
    number: i32,
    title: String,
    at: String,
    person: String,
    note: String,
    #[serde(default)]
    source: String,
}

#[data]
#[derive(Default)]
pub struct Olds {
    pages: BTreeMap<String, Vec<OldFact>>,
    count: usize,
}

impl Olds {
    pub fn learn(&mut self, object: &Object) {
        let page = object.first(&["originalVersion", "originalVersionId"]);
        let state = object.get("contentStatus");
        let is_old = !page.is_empty() && matches!(state.as_str(), "" | "current");
        if !is_old || self.count >= MOST_IN_ALL {
            return;
        }
        self.count += 1;
        self.pages.entry(page).or_default().push(OldFact {
            id: object.get("id"),
            number: object.get("version").parse().unwrap_or(0),
            title: object.get("title"),
            at: object.moment("lastModificationDate"),
            person: object.first(&["lastModifier", "lastModifierName"]),
            note: object.get("versionComment").chars().take(200).collect(),
            source: String::new(),
        });
    }

    pub fn of(&self, page: &str, bodies: &BTreeMap<String, (u64, u64)>) -> Vec<OldFact> {
        let held = self.pages.get(page).into_iter().flatten();
        let mut all: Vec<OldFact> = held
            .filter_map(|old| {
                let (at, length) = bodies.get(&old.id)?;
                let source = format!("{at}:{length}");
                Some(OldFact {
                    source,
                    ..old.clone()
                })
            })
            .collect();
        all.sort_by_key(|old| std::cmp::Reverse(old.number));
        all.truncate(MOST_ON_A_PAGE + 1);
        all
    }
}

struct Around<'a> {
    page: Id,
    hints: &'a [FileHint],
    people: &'a BTreeMap<String, String>,
    held: BTreeMap<String, Option<Shown>>,
}

fn pictures(page: Id, hints: &[FileHint]) -> Result<BTreeMap<String, Option<Shown>>> {
    let files = attachments::of(page)?;
    let shown = files
        .into_iter()
        .filter(|file| attachments::is_picture(&file.media_type));
    let found = shown.filter_map(|file| {
        let hint = hints.iter().find(|hint| hint.name == file.name)?;
        let shown = Shown {
            blob: file.blob,
            pixels: None,
        };
        Some((hint.path.clone(), Some(shown)))
    });
    Ok(found.collect())
}

fn read(transfer: &Transfer, old: &OldFact, around: &Around) -> Result<Option<(Value, usize)>> {
    let Some(text) = text_at(transfer, &old.source)? else {
        return Ok(None);
    };
    let mut blocks = webpage::read(&text).blocks;
    let asked = Asked {
        transfer: transfer.id,
        page: around.page,
        person: &transfer.person,
        source: "",
        hints: around.hints,
        files: &[],
        people: around.people,
        load: &Load::default(),
        held: &around.held,
    };
    settle(&asked, &mut blocks, None)?;
    let found = if blocks.is_empty() {
        doc::blank()
    } else {
        document(blocks)
    };
    let is_good = to_string(&found)?.len() <= MOST_DOC
        && doc::check(&found).is_ok()
        && shape::fault(&found).is_none();
    Ok(is_good.then_some((found, text.len())))
}

pub fn bring_in(
    transfer: &mut Transfer,
    page: &WikiPage,
    more: &Value,
    people: &BTreeMap<String, String>,
) -> Result<usize> {
    let all: Vec<OldFact> = from_value(more["old"].clone()).unwrap_or_default();
    if all.is_empty() {
        return Ok(0);
    }
    let hints: Vec<FileHint> = from_value(more["files"].clone()).unwrap_or_default();
    let around = Around {
        page: page.id,
        hints: &hints,
        people,
        held: pictures(page.id, &hints)?,
    };
    let mut size = 0;
    let mut kept = Vec::new();
    for old in all.iter().take(MOST_ON_A_PAGE) {
        if size > MOST_TEXT {
            break;
        }
        if let Some((doc, read)) = read(transfer, old, &around)? {
            size += read;
            kept.push(Old {
                title: old.title.chars().take(250).collect(),
                doc,
                at: from_value(json!(old.at)).ok(),
                origin: name_of(people, &old.person),
                note: old.note.clone(),
            });
        }
    }
    let is_cut = kept.len() < all.len();
    kept.reverse();
    versions::keep_old(page.id, &transfer.person, kept)?;
    let is_told = transfer.problems.iter().any(|one| one.kind == "versions");
    if is_cut && !is_told {
        let title = transfer.title.clone();
        transfer.note(Problem::new(
            "versions",
            &title,
            &MOST_ON_A_PAGE.to_string(),
        ));
    }
    Ok(size)
}
