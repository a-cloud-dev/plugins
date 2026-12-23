use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::Access;
use crate::language::refuse;
use crate::pages::{self, Look, Place};
use crate::transfer::alone as settle;
use crate::{blocks, document, index, reader, webpage};

const MOST_BYTES: u64 = 512 * 1024;
const MOST_TITLE: usize = 250;

pub fn title_of(name: &str, blocks: &mut Vec<Value>) -> String {
    let is_title = |node: &&Value| node["type"] == "heading" && node["attrs"]["level"] == 1;
    let heading = blocks.first().filter(is_title).map(document::text_of);
    let title = match heading.filter(|title| !title.trim().is_empty()) {
        Some(title) => {
            blocks.remove(0);
            title
        }
        None => name.to_owned(),
    };
    title.trim().chars().take(MOST_TITLE).collect()
}

fn text_of(file: &Blob) -> Result<String> {
    let known = [".md", ".markdown", ".txt", ".html", ".htm"];
    let name = file.name.to_lowercase();
    let text = if file.size <= MOST_BYTES && known.iter().any(|end| name.ends_with(end)) {
        String::from_utf8(file.bytes()?).ok()
    } else {
        None
    };
    text.ok_or_else(|| {
        refuse(
            &format!(
                "{} is not a text, Markdown or HTML file, or it is larger than 512 KB",
                file.name
            ),
            &format!(
                "{} ist keine Text-, Markdown- oder HTML-Datei oder größer als 512 KB",
                file.name
            ),
        )
    })
}

pub fn files(access: &Access, space: Id, files: &[Blob]) -> Result<Vec<Id>> {
    let place = Place {
        space,
        parent: None,
    };
    pages::require_place(access, place)?;
    let mut made = Vec::new();
    for file in files {
        let text = text_of(file)?;
        let text = text.trim_start_matches('\u{feff}');
        let name = file.name.to_lowercase();
        let mut found = if name.ends_with(".html") || name.ends_with(".htm") {
            webpage::read(text).blocks
        } else {
            reader::read(text)
        };
        settle(&mut found);
        let stem = file.name.rsplit_once('.');
        let title = title_of(stem.map_or(&file.name, |(stem, _)| stem), &mut found);
        let doc = if found.is_empty() {
            document::blank()
        } else {
            blocks::document(found)
        };
        document::check(&doc)?;
        let look = Look {
            title: &title,
            emoji: "",
        };
        made.push(pages::insert_published(access.me(), place, look, &doc)?);
    }
    index::refresh(&made)?;
    crate::live::tree_changed(space)?;
    Ok(made)
}
