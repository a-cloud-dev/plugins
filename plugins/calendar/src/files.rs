use std::collections::BTreeMap;
use std::io::BufRead;

use acloud::ErrorKind;
use acloud::blobs::{self, Blob};
use acloud::files::{self, Entry};
use acloud::pages;
use acloud::prelude::*;

use crate::ical::model::{EventView, Link, LinkKind};
use crate::provider::{self, Key};
use crate::{ical, settings, store};

pub const LINKED: &str = "/f/";
const SCHEME: &str = "urn:uuid:";
const MOST_ROWS: usize = 50;
const NAMES_TRIED: u32 = 20;

pub fn handed(id: &str) -> Result<Link> {
    Ok(link(&files::get(id)?))
}

fn link(entry: &Entry) -> Link {
    Link {
        href: format!("{LINKED}{}", entry.id),
        kind: LinkKind::Other,
        title: entry.name.replace(['"', '\r', '\n'], " "),
        rel: None,
        content_type: Some(entry.media_type.clone()).filter(|kind| !kind.is_empty()),
    }
}

fn may_read(id: &str) -> bool {
    files::get(id).is_ok()
}

fn veil_links(links: &mut BTreeMap<String, Link>) {
    for link in links.values_mut() {
        if link
            .href
            .strip_prefix(LINKED)
            .is_some_and(|id| !may_read(id))
        {
            link.title.clear();
        }
    }
}

pub fn veiled(mut view: EventView) -> EventView {
    veil_links(&mut view.fields.links);
    let dates = view.recurrence_overrides.values_mut();
    dates
        .filter_map(|date| date.patch.links.as_mut())
        .for_each(veil_links);
    view
}

pub fn renamed_back(
    held: BTreeMap<String, Link>,
    wanted: &BTreeMap<String, Link>,
) -> BTreeMap<String, Link> {
    let mut wanted = wanted.clone();
    for link in wanted.values_mut().filter(|link| link.title.is_empty()) {
        if let Some(known) = held.get(&link.href) {
            link.title.clone_from(&known.title);
        }
    }
    wanted
}

fn copied(file: &Blob, name: &str) -> Result<Blob> {
    let mut source = file.reader();
    let mut copy = blobs::create(name, &file.media_type)?;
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

fn numbered(name: &str, number: u32) -> String {
    match name.rsplit_once('.') {
        Some((stem, end)) if !stem.is_empty() => format!("{stem} ({number}).{end}"),
        _ => format!("{name} ({number})"),
    }
}

fn kept(file: &Blob, name: &str) -> Result<Link> {
    let folder = settings::mine()?.settings.file_folder;
    if folder.is_empty() {
        return Err(Error::invalid("choose a folder for the files"));
    }
    let content = copied(file, name)?;
    let mut free = name.to_owned();
    for number in 2..=NAMES_TRIED {
        match files::create(&folder, &free, &content) {
            Err(error) if error.kind() == ErrorKind::Conflict => free = numbered(name, number),
            made => return Ok(link(&made?)),
        }
    }
    Ok(link(&files::create(&folder, &free, &content)?))
}

#[acloud::data]
pub struct Chosen {
    pub id: String,
}

pub fn take_chosen(chosen: &Chosen) -> Result<Vec<Link>> {
    Ok(vec![link(&files::get(&chosen.id)?)])
}

pub fn take() -> Result<Vec<Link>> {
    let sent = pages::files();
    if sent.is_empty() {
        return Err(Error::invalid("choose a file"));
    }
    sent.iter().map(|file| kept(file, &file.name)).collect()
}

#[acloud::data]
pub struct Ids {
    pub ids: Vec<String>,
}

#[acloud::data]
pub struct Row {
    pub id: String,
    pub name: String,
}

#[acloud::data]
pub struct Rows {
    pub address: String,
    pub files: Vec<Row>,
}

pub fn rows(asked: &Ids) -> Result<Rows> {
    let mut rows = Vec::new();
    for id in asked.ids.iter().take(MOST_ROWS) {
        match files::get(id) {
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied) => {}
            found => {
                let Entry { id, name, .. } = found?;
                rows.push(Row { id, name });
            }
        }
    }
    Ok(Rows {
        address: acloud::cloud_address()?,
        files: rows,
    })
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

#[acloud::data]
pub struct Saved {
    pub key: String,
    pub event: Option<String>,
}

pub fn save(saved: Saved) -> Result<Link> {
    let file = give(&saved.key, Place { event: saved.event })?;
    let name = file.name.clone();
    kept(&file, &name)
}
