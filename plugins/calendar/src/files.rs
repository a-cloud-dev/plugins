use std::io::BufRead;

use acloud::blobs::{self, Blob};
use acloud::pages;
use acloud::prelude::*;

use crate::ical::model::{Link, LinkKind};
use crate::provider::{self, Key};
use crate::{ical, store};

const SCHEME: &str = "urn:uuid:";
const LARGEST: u64 = 64 * 1024 * 1024;

fn link(file: &Blob) -> Result<Link> {
    Ok(Link {
        href: format!("{SCHEME}{}", store::attach(file)?),
        kind: LinkKind::Other,
        title: file.name.replace(['"', '\r', '\n'], " "),
        rel: None,
        content_type: Some(file.media_type.clone()).filter(|kind| !kind.is_empty()),
    })
}

fn copied(file: &Blob, name: &str, kind: &str) -> Result<Blob> {
    let mut source = file.reader();
    let mut copy = blobs::create(name, kind)?;
    loop {
        let part = source.fill_buf()?;
        let length = part.len();
        if length == 0 {
            return copy.finish();
        }
        copy.write(part)?;
        source.consume(length);
    }
}

#[acloud::data]
pub struct Chosen {
    pub id: String,
}

pub fn take_chosen(chosen: &Chosen) -> Result<Vec<Link>> {
    let entry = acloud::files::get(&chosen.id)?;
    if entry.size > LARGEST {
        return Err(Error::invalid("the file is too large"));
    }
    let copy = copied(&entry.open()?, &entry.name, &entry.media_type)?;
    Ok(vec![link(&copy)?])
}

pub fn take() -> Result<Vec<Link>> {
    let sent = pages::files();
    if sent.is_empty() {
        return Err(Error::invalid("choose a file"));
    }
    sent.iter().map(link).collect()
}

#[acloud::data]
pub struct Place {
    pub event: Option<String>,
}

fn stands_in(key: &str, place: Place) -> Result<bool> {
    let event = place.event.unwrap_or_default();
    let Some((calendar, uid)) = event.split_once('/') else {
        return Ok(false);
    };
    let event = provider::one(Key::new(calendar, uid))?;
    let address = format!("{SCHEME}{key}");
    Ok(event.is_some_and(|event| !event.masked && ical::attaches(&event.data, &address)))
}

pub fn give(key: &str, place: Place) -> Result<Blob> {
    let held = store::attached(key)?;
    if held.person != me()?.id && !stands_in(key, place)? {
        return Err(Error::not_found());
    }
    held.file()
}
