use std::io::BufReader;

use acloud::blobs;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{from_slice, to_vec};

use super::archive::{self, Archive};
use super::entities::Facts;
use super::survey::{self, Form};
use super::unpack::{Outcome, Unpacked, blobs_of};
use super::{Problem, insert_items, talking};
use crate::tables::Transfer;

const MOST_PAGES: usize = 10_000;
const PLANNED_AT_ONCE: usize = 1000;
const MOST_XML: u64 = 1024 * 1024 * 1024;
const SCAN_AT_ONCE: u64 = 6 * 1024 * 1024;
const PART: usize = 256 * 1024;

pub fn read(transfer: &mut Transfer) -> Result<()> {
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
        return unpack(transfer, &archive);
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
    let held: Option<(i64,)> = statement("SELECT count(*) FROM transfer_item WHERE transfer = $1")
        .bind(transfer.id)
        .one()?;
    let held = usize::try_from(held.map_or(0, |(count,)| count))?;
    let end = found.len().min(held + PLANNED_AT_ONCE);
    insert_items(
        transfer.id,
        found.get(held..end).unwrap_or_default(),
        &[],
        held,
    )?;
    transfer.total = i32::try_from(found.len())?;
    if end == found.len() {
        transfer.enter("making");
    }
    Ok(())
}

pub fn unpack(transfer: &mut Transfer, archive: &Archive) -> Result<()> {
    let names = archive.names();
    let name = names.iter().find(|name| name.ends_with("entities.xml"));
    let Some((entry, start)) = name.and_then(|name| archive.find(name)) else {
        transfer.fail("unreadable");
        return Ok(());
    };
    let mut xml = transfer.work.0.xml.take().unwrap_or_default();
    let outcome = xml.go_on(&archive.blob, entry, start)?;
    let is_too_large = xml.size > MOST_XML;
    transfer.work.0.xml = Some(xml);
    match outcome {
        _ if is_too_large => transfer.fail("too_large"),
        Outcome::Broken => transfer.fail("unreadable"),
        Outcome::Whole => transfer.enter("scanning"),
        Outcome::Paused => {}
    }
    Ok(())
}

pub fn scan(transfer: &mut Transfer) -> Result<()> {
    let xml = transfer.work.0.xml.clone().unwrap_or_default();
    let old = transfer.work.0.facts.take();
    let mut facts: Facts = match &old {
        Some(blob) => from_slice(&blobs::get(blob)?.bytes()?)?,
        None => Facts::default(),
    };
    let from = reader_at(&xml, facts.at)?;
    let finished = facts.scan(from, SCAN_AT_ONCE);
    if let Some(old) = old {
        blobs::release(&old)?;
    }
    match finished {
        None => transfer.fail("unreadable"),
        Some(true) => {
            plan(transfer, &facts.pages())?;
            if transfer.state == "making" {
                keep_talk(transfer, &facts)?;
            }
        }
        Some(false) => {}
    }
    if transfer.state == "scanning" {
        transfer.work.0.facts = Some(talking::keep("facts", &to_vec(&facts)?)?);
    }
    Ok(())
}

fn keep_talk(transfer: &mut Transfer, facts: &Facts) -> Result<()> {
    let remarks = facts.remarks();
    if facts.talk.is_cut {
        transfer.note(Problem::new("remarks_cut", &transfer.title.clone(), ""));
    }
    if !facts.talk.people.is_empty() {
        transfer.work.0.people = Some(talking::keep("people", &to_vec(&facts.talk.people)?)?);
    }
    if !remarks.is_empty() {
        transfer.work.0.remarks = Some(talking::keep("remarks", &to_vec(&remarks)?)?);
    }
    Ok(())
}

fn reader_at(xml: &Unpacked, at: u64) -> Result<impl std::io::BufRead> {
    let mut from = archive::Disk::over(blobs_of(&xml.parts)?);
    from.move_to(at);
    Ok(BufReader::with_capacity(PART, from))
}
