use std::collections::BTreeMap;
use std::io::Read;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, from_value, to_string};

use super::archive::{self, Archive};
use super::entities::body_text;
use super::load::ONE_LOAD;
use super::settle::{Asked, FileHint, Settled, settle};
use super::unpack::blobs_of;
use super::{Problem, reading, talking};
use crate::access::Access;
use crate::blocks::{child_pages, document};
use crate::pages::{self, Look, Place};
use crate::tables::{Transfer, WikiPage};
use crate::webpage::{self, Read as WebRead};
use crate::{
    blog, compose, document as doc, import, index, reader, shape, shortcuts, social, versions,
};

const MAKE_AT_ONCE: i64 = 60;
const FILL_AT_ONCE: i64 = 10;
const ONE_STEP: usize = 400 * 1024;
const MOST_TEXT: u64 = 4 * 1024 * 1024;
const MOST_DOC: usize = 180 * 1024;
const PARTS_AT_ONCE: usize = 25;

struct Item {
    title: String,
    source: String,
    more: Value,
    page: Id,
}

type People = BTreeMap<String, String>;
type Unmade = (Id, String, String, Option<String>, Option<Id>);
type Unfilled = (Id, String, String, Json<Value>, Option<Id>);

pub fn step(access: &Access, transfer: &mut Transfer) -> Result<()> {
    match transfer.state.as_str() {
        "reading" => reading::read(transfer),
        "scanning" => reading::scan(transfer),
        "making" => make(transfer),
        "talking" => talking::step(access, transfer),
        _ => fill(access, transfer),
    }
}

fn make(transfer: &mut Transfer) -> Result<()> {
    let rows: Vec<Unmade> = statement(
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
    let rows: Vec<Unfilled> = statement(
        "SELECT id, title, source, more, page FROM transfer_item
         WHERE transfer = $1 AND NOT is_done ORDER BY position LIMIT $2",
    )
    .bind(transfer.id)
    .bind(FILL_AT_ONCE)
    .rows()?;
    if rows.is_empty() {
        transfer.enter("talking");
        return crate::live::tree_changed(transfer.space);
    }
    let mut archive = match &transfer.work.0.source {
        Some(source) => archive::open(source)?,
        None => None,
    };
    if let Some(archive) = &archive
        && transfer.work.0.load.go_on(archive)?
    {
        return Ok(());
    }
    let people = talking::people(transfer)?;
    let mut written = 0;
    for (id, title, source, more, page) in rows {
        if let Some(page) = page {
            let item = Item {
                title,
                source,
                more: more.0,
                page,
            };
            let size = fill_one(access, transfer, (&item, &people), archive.as_mut())?;
            let Some(size) = size else {
                return Ok(());
            };
            written += size;
            transfer.work.0.load.clear()?;
        }
        statement("UPDATE transfer_item SET is_done = true WHERE id = $1")
            .bind(id)
            .execute()?;
        transfer.done += 1;
        transfer.tries = 0;
        transfer.clone().update()?;
        acloud::db::save()?;
        let taken = archive.as_ref().map_or(0, |held| held.taken);
        if written > ONE_STEP || taken > ONE_LOAD {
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
    text_at(transfer, &item.source)
}

pub fn text_at(transfer: &Transfer, source: &str) -> Result<Option<String>> {
    let range = source.split_once(':');
    let range = range.and_then(|(at, length)| Some((at.parse().ok()?, length.parse().ok()?)));
    let (Some((at, length)), Some(xml)): (Option<(u64, u64)>, _) = (range, &transfer.work.0.xml)
    else {
        return Ok(None);
    };
    if length > MOST_TEXT {
        return Ok(None);
    }
    let mut from = archive::Disk::over(blobs_of(&xml.parts)?);
    from.move_to(at);
    let mut bytes: Vec<u8> = Vec::new();
    if from.take(length).read_to_end(&mut bytes).is_err() {
        return Ok(None);
    }
    Ok(Some(body_text(&String::from_utf8_lossy(&bytes))))
}

struct Front {
    emoji: String,
    posted: String,
    shortcut: Option<i32>,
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
    let word = |name: &str| {
        let found = get(name).and_then(|found| found.as_str().map(str::to_owned));
        found.unwrap_or_default()
    };
    Front {
        emoji: word("emoji:"),
        posted: word("posted:"),
        shortcut: get("shortcut:").and_then(|found| from_value(found).ok()),
        labels: list("labels:"),
        files: list("files:"),
    }
}

fn read_text(form: &str, text: &str) -> WebRead {
    if form != "markdown" {
        return webpage::read(text);
    }
    let front = front(text);
    WebRead {
        blocks: reader::read(text),
        emoji: front.emoji,
        posted: front.posted,
        shortcut: front.shortcut,
        labels: front.labels,
        files: front
            .files
            .into_iter()
            .map(|path| (path, String::new()))
            .collect(),
        ..WebRead::default()
    }
}

fn settle_one(
    access: &Access,
    transfer: &mut Transfer,
    (item, people): (&Item, &People),
    (title, read): (&str, &mut WebRead),
    archive: Option<&mut Archive>,
) -> Result<bool> {
    let hints: Vec<FileHint> = from_value(item.more["files"].clone()).unwrap_or_default();
    let asked = Asked {
        transfer: transfer.id,
        page: item.page,
        person: access.me(),
        source: &item.source,
        hints: &hints,
        files: &read.files,
        people,
        load: &transfer.work.0.load,
    };
    let missing = match settle(&asked, &mut read.blocks, archive)? {
        Settled::Missing(names) => names,
        Settled::Waits(heavy) => {
            transfer.work.0.load.under_way = Some(heavy);
            return Ok(false);
        }
    };
    for name in missing {
        transfer.note(Problem::new("file", title, &name).on(item.page));
    }
    Ok(true)
}

fn fill_one(
    access: &Access,
    transfer: &mut Transfer,
    (item, people): (&Item, &People),
    mut archive: Option<&mut Archive>,
) -> Result<Option<usize>> {
    let raw = match item.source.as_str() {
        "" => None,
        _ => raw_text(transfer, item, archive.as_deref_mut())?,
    };
    if raw.is_none() && !item.source.is_empty() {
        transfer.note(Problem::new("too_long", &item.title, "").on(item.page));
    }
    let size = raw.as_ref().map_or(0, String::len);
    let mut read = raw.map_or_else(WebRead::default, |text| read_text(&transfer.form, &text));
    let title = match transfer.form.as_str() {
        "markdown" => import::title_of(&item.title, &mut read.blocks),
        _ => item.title.clone(),
    };
    for name in &read.left_out {
        let kind = match name.as_str() {
            webpage::PERSON => "person",
            webpage::EMBEDDED => "embedded",
            _ => "left_out",
        };
        transfer.note(Problem::new(kind, &title, name).on(item.page));
    }
    let labels: Vec<String> = from_value(item.more["labels"].clone()).unwrap_or_default();
    read.labels.extend(labels);
    let heard = transfer.problems.clone();
    let is_settled = settle_one(
        access,
        transfer,
        (item, people),
        (&title, &mut read),
        archive,
    )?;
    if !is_settled {
        transfer.problems = heard;
        return Ok(None);
    }
    if compose::is_empty(&read.blocks) && item.source.is_empty() {
        read.blocks = vec![child_pages()];
    }
    let page = WikiPage::get(item.page)?;
    let page = WikiPage {
        emoji: read.emoji.chars().take(8).collect(),
        ..page
    }
    .update()?;
    social::put_labels(page.id, &read.labels)?;
    if transfer.work.0.parent.is_none() {
        shortcuts::bring_in(access, &page, read.shortcut)?;
    }
    let posted = match item.more["posted"].as_str() {
        Some(posted) => Some(posted.to_owned()),
        None => Some(read.posted).filter(|posted| !posted.is_empty()),
    };
    if let Some(posted) = posted {
        blog::make(&page, from_value(Value::from(posted)).ok())?;
    }
    write(transfer, page, &title, read.blocks)?;
    Ok(Some(size))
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
    let id = page.id;
    let (parts, is_cut) = parts(blocks);
    if is_cut {
        transfer.note(Problem::new("cut", title, "").on(id));
    }
    if parts.len() > 1 {
        transfer.note(Problem::new("split", title, &parts.len().to_string()).on(id));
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
        versions::write(
            &page,
            versions::Authors::only(&transfer.person),
            &title,
            &text,
            versions::IMPORTED,
        )?;
    }
    index::write(&written)
}
