use std::collections::BTreeMap;
use std::io::Read;

use acloud::blobs;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, from_slice, from_value, to_string, to_vec};

use super::archive::{self, Archive};
use super::entities::{Facts, body_text};
use super::settle::{Asked, FileHint, settle};
use super::survey::{self, Form};
use super::{Problem, insert_items};
use crate::access::Access;
use crate::blocks::{child_pages, document};
use crate::pages::{self, Look, Place};
use crate::tables::{Transfer, WikiPage};
use crate::webpage::Read as WebRead;
use crate::{compose, document as doc, import, index, language, reader, shape, social, versions};

const MOST_PAGES: usize = 10_000;
const MAKE_AT_ONCE: i64 = 60;
const FILL_AT_ONCE: i64 = 10;
const ONE_STEP: usize = 400 * 1024;
const MOST_TEXT: u64 = 4 * 1024 * 1024;
const MOST_XML: u64 = 200 * 1024 * 1024;
const SCAN_AT_ONCE: u64 = 6 * 1024 * 1024;
const PART: usize = 256 * 1024;
const MOST_DOC: usize = 180 * 1024;
const PARTS_AT_ONCE: usize = 25;

struct Item {
    title: String,
    source: String,
    more: Value,
    page: Id,
}

pub fn step(access: &Access, transfer: &mut Transfer) -> Result<()> {
    match transfer.state.as_str() {
        "reading" => read(transfer),
        "scanning" => scan(transfer),
        "making" => make(transfer),
        _ => fill(access, transfer),
    }
}

fn read(transfer: &mut Transfer) -> Result<()> {
    let source = transfer.work.0.source.clone().unwrap_or_default();
    let Some(mut archive) = archive::open(&source)? else {
        transfer.fail("unreadable");
        return Ok(());
    };
    let Some(form) = survey::form_of(&archive.names()) else {
        transfer.fail("unknown");
        return Ok(());
    };
    form.name().clone_into(&mut transfer.form);
    if form == Form::Xml {
        return unpack(transfer, &mut archive);
    }
    let found = survey::pages(&mut archive, form);
    plan(transfer, &found)
}

fn plan(transfer: &mut Transfer, found: &[survey::Found]) -> Result<()> {
    if found.is_empty() || found.len() > MOST_PAGES {
        transfer.fail(if found.is_empty() {
            "unknown"
        } else {
            "too_many"
        });
        return Ok(());
    }
    insert_items(transfer.id, found, &[])?;
    transfer.total = i32::try_from(found.len())?;
    transfer.enter("making");
    Ok(())
}

fn unpack(transfer: &mut Transfer, archive: &mut Archive) -> Result<()> {
    let names = archive.names();
    let name = names.iter().find(|name| name.ends_with("entities.xml"));
    let Some(from) = name.and_then(|name| archive.stream(name)) else {
        transfer.fail("unreadable");
        return Ok(());
    };
    let mut from = from.take(MOST_XML + 1);
    let mut upload = blobs::create("entities.xml", "application/xml")?;
    let mut part = vec![0; PART];
    loop {
        match from.read(&mut part) {
            Ok(0) => break,
            Ok(length) => upload.write(&part[..length])?,
            Err(_) => {
                transfer.fail("unreadable");
                return Ok(());
            }
        }
    }
    if from.limit() == 0 {
        transfer.fail("too_large");
        return Ok(());
    }
    let blob = upload.finish()?;
    blob.keep()?;
    transfer.work.0.xml = Some(blob.id);
    transfer.enter("scanning");
    Ok(())
}

fn scan(transfer: &mut Transfer) -> Result<()> {
    let xml = blobs::get(transfer.work.0.xml.as_deref().unwrap_or_default())?;
    let old = transfer.work.0.facts.take();
    let mut facts: Facts = match &old {
        Some(blob) => from_slice(&blobs::get(blob)?.bytes()?)?,
        None => Facts::default(),
    };
    let from = acloud_reader(&xml, facts.at);
    let finished = facts.scan(from, SCAN_AT_ONCE);
    if let Some(old) = old {
        blobs::release(&old)?;
    }
    match finished {
        None => {
            transfer.fail("unreadable");
            Ok(())
        }
        Some(true) => plan(transfer, &facts.pages()),
        Some(false) => {
            let held = blobs::store("facts", "application/json", &to_vec(&facts)?)?;
            held.keep()?;
            transfer.work.0.facts = Some(held.id);
            Ok(())
        }
    }
}

fn acloud_reader(blob: &blobs::Blob, at: u64) -> impl std::io::BufRead {
    let mut from = archive::Disk::of(blob.clone());
    from.move_to(at);
    std::io::BufReader::with_capacity(PART, from)
}

fn make(transfer: &mut Transfer) -> Result<()> {
    let rows: Vec<(Id, String, String, Option<String>, Option<Id>)> = statement(
        "SELECT i.id, i.place, i.title, i.parent, (SELECT q.page FROM transfer_item q WHERE q.transfer = i.transfer AND q.place = i.parent)
         FROM transfer_item i WHERE i.transfer = $1 AND i.page IS NULL AND NOT i.is_done ORDER BY i.position LIMIT $2",
    )
    .bind(transfer.id)
    .bind(MAKE_AT_ONCE)
    .rows()?;
    if rows.is_empty() {
        transfer.enter("filling");
        return Ok(());
    }
    let mut made: BTreeMap<String, Id> = BTreeMap::new();
    for (item, name, title, above, known) in rows {
        let parent = above.and_then(|above| made.get(&above).copied()).or(known);
        let place = Place {
            space: transfer.space,
            parent: parent.or(transfer.work.0.parent),
        };
        let look = Look {
            title: &title,
            emoji: "",
        };
        let page = pages::insert(&transfer.person, place, look)?;
        made.insert(name, page.id);
        statement("UPDATE transfer_item SET page = $2 WHERE id = $1")
            .bind(item)
            .bind(page.id)
            .execute()?;
    }
    Ok(())
}

fn fill(access: &Access, transfer: &mut Transfer) -> Result<()> {
    if access
        .require_open_space(transfer.space, crate::access::Role::Edit)
        .is_err()
    {
        transfer.fail("rights");
        return Ok(());
    }
    let rows: Vec<(Id, String, String, Json<Value>, Option<Id>)> = statement(
        "SELECT id, title, source, more, page FROM transfer_item
         WHERE transfer = $1 AND NOT is_done ORDER BY position LIMIT $2",
    )
    .bind(transfer.id)
    .bind(FILL_AT_ONCE)
    .rows()?;
    if rows.is_empty() {
        transfer.enter("done");
        return crate::live::tree_changed(transfer.space);
    }
    let mut archive = match &transfer.work.0.source {
        Some(source) => archive::open(source)?,
        None => None,
    };
    let mut written = 0;
    for (id, title, source, more, page) in rows {
        if let Some(page) = page {
            let item = Item {
                title,
                source,
                more: more.0,
                page,
            };
            written += fill_one(access, transfer, &item, archive.as_mut())?;
        }
        statement("UPDATE transfer_item SET is_done = true WHERE id = $1")
            .bind(id)
            .execute()?;
        transfer.done += 1;
        transfer.tries = 0;
        transfer.clone().update()?;
        acloud::db::save()?;
        if written > ONE_STEP {
            break;
        }
    }
    Ok(())
}

fn raw_text(
    transfer: &Transfer,
    item: &Item,
    archive: Option<&mut Archive>,
) -> Result<Option<String>> {
    if transfer.form != "xml" {
        return Ok(archive.and_then(|held| held.text(&item.source, MOST_TEXT)));
    }
    let range = item.source.split_once(':');
    let range = range.and_then(|(at, length)| Some((at.parse().ok()?, length.parse().ok()?)));
    let (Some((at, length)), Some(xml)): (Option<(u64, u64)>, _) = (range, &transfer.work.0.xml)
    else {
        return Ok(None);
    };
    if length > MOST_TEXT {
        return Ok(None);
    }
    let blob = blobs::get(xml)?;
    let mut bytes: Vec<u8> = Vec::new();
    while (bytes.len() as u64) < length {
        let left = u32::try_from((length - bytes.len() as u64).min(1024 * 1024))?;
        let part = blob.read(at + bytes.len() as u64, left)?;
        if part.is_empty() {
            break;
        }
        bytes.extend(part);
    }
    Ok(Some(body_text(&String::from_utf8_lossy(&bytes))))
}

struct Front {
    emoji: String,
    labels: Vec<String>,
    files: Vec<String>,
}

fn front(text: &str) -> Front {
    let head = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---"))
        .map_or("", |(head, _)| head);
    let get = |name: &str| {
        let line = head.lines().find_map(|line| line.strip_prefix(name));
        line.and_then(|raw| acloud::serde_json::from_str::<Value>(raw.trim()).ok())
    };
    let list = |name: &str| {
        let found = get(name).and_then(|found| from_value(found).ok());
        found.unwrap_or_default()
    };
    Front {
        emoji: get("emoji:")
            .and_then(|found| found.as_str().map(str::to_owned))
            .unwrap_or_default(),
        labels: list("labels:"),
        files: list("files:"),
    }
}

fn read_text(form: &str, text: &str) -> WebRead {
    if form != "markdown" {
        return crate::webpage::read(text);
    }
    let front = front(text);
    WebRead {
        blocks: reader::read(text),
        emoji: front.emoji,
        labels: front.labels,
        files: front
            .files
            .into_iter()
            .map(|path| (path, String::new()))
            .collect(),
        ..WebRead::default()
    }
}

fn fill_one(
    access: &Access,
    transfer: &mut Transfer,
    item: &Item,
    mut archive: Option<&mut Archive>,
) -> Result<usize> {
    let raw = match item.source.as_str() {
        "" => None,
        _ => raw_text(transfer, item, archive.as_deref_mut())?,
    };
    if raw.is_none() && !item.source.is_empty() {
        transfer.note(Problem::new("too_long", &item.title, ""));
    }
    let size = raw.as_ref().map_or(0, String::len);
    let mut read = raw.map_or_else(WebRead::default, |text| read_text(&transfer.form, &text));
    let title = match transfer.form.as_str() {
        "markdown" => import::title_of(&item.title, &mut read.blocks),
        _ => item.title.clone(),
    };
    for name in &read.left_out {
        transfer.note(Problem::new("left_out", &title, name));
    }
    let hints: Vec<FileHint> = from_value(item.more["files"].clone()).unwrap_or_default();
    let labels: Vec<String> = from_value(item.more["labels"].clone()).unwrap_or_default();
    read.labels.extend(labels);
    let asked = Asked {
        transfer: transfer.id,
        page: item.page,
        person: access.me(),
        source: &item.source,
        hints: &hints,
        files: &read.files,
    };
    let missing = settle(&asked, &mut read.blocks, archive)?;
    for name in missing {
        transfer.note(Problem::new("file", &title, &name));
    }
    if compose::is_empty(&read.blocks) && item.source.is_empty() {
        let label = language::pick(access.german(), "Unterseiten", "Child pages");
        read.blocks = vec![child_pages(label)];
    }
    let page = WikiPage::get(item.page)?;
    let page = WikiPage {
        emoji: read.emoji.chars().take(8).collect(),
        ..page
    }
    .update()?;
    social::put_labels(page.id, &read.labels)?;
    write(transfer, page, &title, read.blocks)?;
    Ok(size)
}

fn parts(blocks: Vec<Value>) -> (Vec<Vec<Value>>, bool) {
    let mut parts = vec![Vec::new()];
    let mut held = 0;
    let mut is_cut = false;
    for block in blocks {
        let size = to_string(&block).map_or(usize::MAX, |text| text.len());
        let alone = document(vec![block]);
        if size > MOST_DOC || doc::check(&alone).is_err() || shape::fault(&alone).is_some() {
            is_cut = true;
            continue;
        }
        if held + size > MOST_DOC {
            parts.push(Vec::new());
            held = 0;
        }
        held += size;
        if let (Some(part), Some(block)) = (parts.last_mut(), doc::children(&alone).first()) {
            part.push(block.clone());
        }
    }
    let is_long = parts.len() > PARTS_AT_ONCE;
    parts.truncate(PARTS_AT_ONCE);
    (parts, is_cut || is_long)
}

fn write(transfer: &mut Transfer, page: WikiPage, title: &str, blocks: Vec<Value>) -> Result<()> {
    let (parts, is_cut) = parts(blocks);
    if is_cut {
        transfer.note(Problem::new("cut", title, ""));
    }
    if parts.len() > 1 {
        transfer.note(Problem::new("split", title, &parts.len().to_string()));
    }
    let mut written = vec![page.id];
    let place = Place {
        space: page.space,
        parent: Some(page.id),
    };
    let mut target = Some(page);
    for (at, blocks) in parts.into_iter().enumerate() {
        let text = if blocks.is_empty() {
            doc::blank()
        } else {
            document(blocks)
        };
        let title = if at == 0 {
            title.to_owned()
        } else {
            format!(
                "{} ({})",
                title.chars().take(240).collect::<String>(),
                at + 1
            )
        };
        let page = match target.take() {
            Some(page) => page,
            None => {
                let look = Look {
                    title: &title,
                    emoji: "",
                };
                let more = pages::insert(&transfer.person, place, look)?;
                written.push(more.id);
                more
            }
        };
        versions::write(&page, &transfer.person, &title, &text, versions::IMPORTED)?;
    }
    index::write(&written)
}
