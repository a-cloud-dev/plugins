use std::collections::{HashMap, HashSet};
use std::io::BufRead;

use acloud::ErrorKind;
use acloud::blobs::{self, Blob};
use acloud::files::{self, Entry};
use acloud::prelude::*;

use crate::context::Caller;
use crate::live;
use crate::messages::{FileView, MessageView};
use crate::messenger as chat;
use crate::writing::Words;

const ROOMS_AT_ONCE: usize = 500;
const MOST_FILES: usize = 10;
const MOST_BYTES: u64 = 20 * 1024 * 1024;

#[data]
#[derive(Clone)]
pub struct ChosenFile {
    pub id: String,
    pub name: String,
    pub size: u64,
}

pub struct Known {
    files: HashMap<String, Entry>,
    cloud: String,
}

fn readable(id: &str) -> Result<Option<Entry>> {
    match files::get(id) {
        Ok(entry) if entry.is_folder() => Ok(None),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied) => Ok(None),
        found => found.map(Some),
    }
}

pub fn known<'a>(nodes: impl Iterator<Item = &'a String>) -> Result<Known> {
    let nodes: HashSet<&String> = nodes.collect();
    let cloud = if nodes.is_empty() {
        String::new()
    } else {
        acloud::cloud_address()?
    };
    let mut files = HashMap::new();
    for node in nodes {
        if let Some(entry) = readable(node)? {
            files.insert(node.clone(), entry);
        }
    }
    Ok(Known { files, cloud })
}

pub fn way(cloud: &str, entry: &Entry) -> String {
    if !cloud.starts_with("https://") {
        return String::new();
    }
    let name = encoded(&entry.name);
    format!("{cloud}/files/search?q={name}&open={}", entry.id)
}

pub fn encoded(text: &str) -> String {
    text.bytes().map(written).collect()
}

fn written(byte: u8) -> String {
    if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
        char::from(byte).to_string()
    } else {
        format!("%{byte:02X}")
    }
}

impl Known {
    pub fn measured(
        &self,
        (event, node, name, size): (String, Option<String>, String, i64),
    ) -> (String, Option<String>, String, i64) {
        match node.as_deref().and_then(|node| self.files.get(node)) {
            Some(entry) => {
                let size = i64::try_from(entry.size).unwrap_or(i64::MAX);
                (event, None, entry.name.clone(), size)
            }
            None => (event, node, name, size),
        }
    }

    fn view(&self, node: &str) -> FileView {
        let Some(entry) = self.files.get(node) else {
            return FileView::hidden(node);
        };
        FileView {
            address: format!("{node}-{}", entry.changed_at.unix_seconds()),
            name: entry.name.clone(),
            media_type: entry.media_type.clone(),
            size: entry.size,
            ready: false,
            node: Some(node.to_owned()),
            way: way(&self.cloud, entry),
            hidden: false,
        }
    }
}

pub fn fill<'a>(messages: impl Iterator<Item = &'a mut MessageView>) -> Result<()> {
    let mut messages: Vec<&mut MessageView> = messages.collect();
    let nodes: Vec<String> = messages
        .iter()
        .filter_map(|message| message.file.as_ref()?.node.clone())
        .collect();
    let known = known(nodes.iter())?;
    for message in &mut messages {
        let node = message.file.as_ref().and_then(|file| file.node.as_ref());
        let Some(file) = node.map(|node| known.view(node)) else {
            continue;
        };
        if file.is_picture() {
            "image".clone_into(&mut message.kind);
        }
        message.file = Some(file);
    }
    Ok(())
}

fn chosen(entry: Entry) -> ChosenFile {
    ChosenFile {
        id: entry.id,
        name: entry.name,
        size: entry.size,
    }
}

pub fn choose(id: &str) -> Result<ChosenFile> {
    readable(id)?.map(chosen).ok_or_else(Error::not_found)
}

pub fn copied(file: &Blob) -> Result<Blob> {
    let mut source = file.reader();
    let mut copy = blobs::create(&file.name, &file.media_type)?;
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

pub fn brought(words: &Words) -> Result<Vec<Blob>> {
    if words.nodes.len() + words.copies.len() > MOST_FILES {
        return Err(Error::invalid("problem.tooMany"));
    }
    words.nodes.iter().try_for_each(|id| choose(id).map(drop))?;
    words.copies.iter().map(|id| copy(id)).collect()
}

fn copy(id: &str) -> Result<Blob> {
    let file = readable(id)?.ok_or_else(Error::not_found)?;
    if file.size > MOST_BYTES {
        return Err(Error::invalid("problem.tooLarge"));
    }
    copied(&files::open(id)?)
}

pub fn replace(caller: &Caller, room: &str, event: &str) -> Result<()> {
    let node = chat::linked_in(caller, room, event)?;
    chat::own_copy(caller, room, event, copy(&node)?)
}

pub fn changed(node: &str) -> Result<()> {
    let mut after = String::new();
    loop {
        let rooms = chat::rooms_with(node, &after, ROOMS_AT_ONCE)?;
        rooms.iter().try_for_each(|room| live::room_changed(room))?;
        match rooms.into_iter().next_back() {
            Some(last) => after = last,
            None => return Ok(()),
        }
        acloud::db::save()?;
    }
}

#[acloud::pages(part)]
pub mod filed {
    use acloud::pages::{Answer, data, done};
    use acloud::prelude::*;

    use crate::context::caller;

    #[data]
    struct Pointed {
        id: String,
    }

    #[post("/files/chosen")]
    fn choose(wanted: Json<Pointed>) -> Result<Answer> {
        caller()?;
        data(&super::choose(&wanted.id)?)
    }

    #[data]
    struct Linked {
        event: String,
    }

    #[post("/c/{room}/copied")]
    fn replace(room: String, wanted: Json<Linked>) -> Result<Answer> {
        super::replace(&caller()?, &room, &wanted.event)?;
        Ok(done())
    }
}
