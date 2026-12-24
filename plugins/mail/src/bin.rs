use std::collections::HashSet;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json;

use crate::index;
use crate::mailbox::{self, Folders, Kind, Narrow};
use crate::tables::{Binned, Preference};

const PAUSE: i64 = 20 * 3600;
const KEPT_DAYS: i64 = 30;
const PAGES: usize = 50;
const A_PAGE: u32 = 100;

fn listed(messages: &[String]) -> Result<String> {
    serde_json::to_string(messages).map_err(|_| Error::invalid("messages"))
}

pub fn forget(person: &str, messages: &[String]) -> Result<()> {
    if messages.is_empty() {
        return Ok(());
    }
    statement(
        "DELETE FROM binned WHERE person = $1
         AND message = ANY(ARRAY(SELECT jsonb_array_elements_text($2::text::jsonb)))",
    )
    .bind(person.to_owned())
    .bind(listed(messages)?)
    .execute()?;
    Ok(())
}

fn note(person: &str, messages: &[String], now: Timestamp) -> Result<()> {
    statement(
        "INSERT INTO binned (person, message, since)
         SELECT $1, found, $3 FROM jsonb_array_elements_text($2::text::jsonb) found
         ON CONFLICT DO NOTHING",
    )
    .bind(person.to_owned())
    .bind(listed(messages)?)
    .bind(now)
    .execute()?;
    Ok(())
}

fn inside(folder: &str) -> Result<(Vec<String>, bool)> {
    let narrow = Narrow {
        folder: Some(folder.to_owned()),
        ..Narrow::default()
    };
    let mut found = Vec::new();
    let mut after = None;
    for _ in 0..PAGES {
        let page = mailbox::talks(&narrow, after.as_deref(), A_PAGE)?;
        let heads = mailbox::heads(&page.talks)?;
        let here = heads.into_iter().filter(|head| head.is_in(folder));
        found.extend(here.map(|head| head.id));
        after = page.next;
        if after.is_none() {
            return Ok((found, true));
        }
    }
    Ok((found, false))
}

pub fn sweep(row: Preference, folders: &Folders, now: Timestamp) -> Result<()> {
    if now.unix_seconds() - row.binned_at < PAUSE {
        return Ok(());
    }
    let person = row.person.clone();
    Preference {
        binned_at: now.unix_seconds(),
        ..row
    }
    .update()?;
    let old = now.unix_seconds() - KEPT_DAYS * 86_400;
    let mut here = HashSet::new();
    let mut whole = true;
    let mut found = Vec::new();
    for kind in [Kind::Spam, Kind::Trash] {
        let (messages, complete) = inside(folders.of(kind)?)?;
        note(&person, &messages, now)?;
        here.extend(messages.iter().cloned());
        whole &= complete;
        found.push((kind, messages));
    }
    let rows = Binned::query()
        .filter(Binned::PERSON.eq(person.clone()))
        .all()?;
    if whole {
        let away: Vec<String> = rows
            .iter()
            .filter(|row| !here.contains(&row.message))
            .map(|row| row.message.clone())
            .collect();
        forget(&person, &away)?;
    }
    let due: HashSet<&str> = rows
        .iter()
        .filter(|row| row.since.unix_seconds() <= old)
        .map(|row| row.message.as_str())
        .collect();
    for (kind, messages) in found {
        let gone: Vec<String> = messages
            .into_iter()
            .filter(|message| due.contains(message.as_str()))
            .collect();
        if !gone.is_empty() {
            remove(&person, kind, &gone)?;
        }
    }
    Ok(())
}

fn remove(person: &str, kind: Kind, gone: &[String]) -> Result<()> {
    if kind != Kind::Trash {
        mailbox::remove(gone)?;
    }
    mailbox::remove(gone)?;
    index::forget(gone)?;
    forget(person, gone)
}
