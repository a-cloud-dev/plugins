use std::collections::BTreeMap;

use acloud::blobs;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, from_slice, from_value, json};

use super::incoming::text_at;
use super::load::Load;
use super::remarks::{Remark, name_of};
use super::settle::{Asked, settle};
use super::{Problem, json_list};
use crate::access::Access;
use crate::blocks::{document, p};
use crate::comments::{self, Kept};
use crate::document::text_of;
use crate::tables::Transfer;
use crate::webpage;

const AT_ONCE: usize = 100;
const MOST_LETTERS: usize = 9_000;

pub fn keep(name: &str, found: &[u8]) -> Result<String> {
    let blob = blobs::store(name, "application/json", found)?;
    blob.keep()?;
    Ok(blob.id)
}

pub fn people(transfer: &Transfer) -> Result<BTreeMap<String, String>> {
    match &transfer.work.0.people {
        Some(blob) => Ok(from_slice(&blobs::get(blob)?.bytes()?)?),
        None => Ok(BTreeMap::new()),
    }
}

fn batch(all: &[Remark], from: usize) -> &[Remark] {
    let left = all.get(from..).unwrap_or_default();
    let mut end = left.len().min(AT_ONCE);
    while end < left.len() && left[end].root == left[end - 1].root && end < AT_ONCE * 5 {
        end += 1;
    }
    &left[..end]
}

fn pages_of(transfer: Id, some: &[Remark]) -> Result<BTreeMap<String, Id>> {
    let mut wanted: Vec<String> = some.iter().map(|one| one.page.clone()).collect();
    wanted.dedup();
    let rows: Vec<(String, Id)> = statement(
        "SELECT place, page FROM transfer_item WHERE transfer = $1 AND page IS NOT NULL
         AND place = ANY(ARRAY(SELECT jsonb_array_elements_text($2))) LIMIT 5000",
    )
    .bind(transfer)
    .bind(json_list(&wanted))
    .rows()?;
    Ok(rows.into_iter().collect())
}

fn body_of(
    access: &Access,
    transfer: &Transfer,
    (page, one): (Id, &Remark),
    people: &BTreeMap<String, String>,
) -> Result<Option<Value>> {
    let Some(text) = text_at(transfer, &one.source)? else {
        return Ok(None);
    };
    let mut blocks = webpage::read(&text).blocks;
    let asked = Asked {
        transfer: transfer.id,
        page,
        person: access.me(),
        source: "",
        hints: &[],
        files: &[],
        people,
        load: &Load::default(),
        held: &BTreeMap::new(),
    };
    settle(&asked, &mut blocks, None)?;
    let doc = document(blocks);
    if comments::check_body(&doc).is_ok() {
        return Ok(Some(doc));
    }
    let plain: String = text_of(&doc).chars().take(MOST_LETTERS).collect();
    Ok((!plain.is_empty()).then(|| document(vec![p(&plain)])))
}

pub fn step(access: &Access, transfer: &mut Transfer) -> Result<()> {
    let Some(blob) = transfer.work.0.remarks.clone() else {
        transfer.enter("done");
        return Ok(());
    };
    let all: Vec<Remark> = from_slice(&blobs::get(&blob)?.bytes()?)?;
    let some = batch(&all, transfer.work.0.remarked);
    let known = people(transfer)?;
    let pages = pages_of(transfer.id, some)?;
    let mut roots: BTreeMap<&str, Id> = BTreeMap::new();
    for one in some {
        let Some(page) = pages.get(&one.page).copied() else {
            continue;
        };
        let parent = roots.get(one.root.as_str()).copied();
        let Some(body) = body_of(access, transfer, (page, one), &known)? else {
            transfer.note(Problem::new("remark", &transfer.title.clone(), "").on(page));
            continue;
        };
        let made = comments::keep(Kept {
            page,
            parent,
            importer: access.me(),
            origin: name_of(&known, &one.person),
            body,
            quote: &one.quote,
            is_resolved: one.is_resolved,
            at: from_value(json!(one.at)).ok(),
        })?;
        roots.entry(&one.root).or_insert(made);
    }
    transfer.work.0.remarked += some.len();
    if some.is_empty() {
        transfer.enter("done");
    }
    Ok(())
}
