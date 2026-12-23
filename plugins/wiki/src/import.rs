use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::Access;
use crate::language::refuse;
use crate::pages::{self, Look, Place};
use crate::{blocks, document, index, reader};

const MOST_BYTES: u64 = 512 * 1024;
const MOST_TITLE: usize = 250;

fn title_of(name: &str, blocks: &mut Vec<Value>) -> String {
    let first = blocks.first().filter(|node| node["type"] == "heading");
    let heading = first
        .filter(|node| node["attrs"]["level"] == 1)
        .map(document::text_of);
    let title = match heading.filter(|title| !title.trim().is_empty()) {
        Some(title) => {
            blocks.remove(0);
            title
        }
        None => name.rsplit_once('.').map_or(name, |(stem, _)| stem).into(),
    };
    title.trim().chars().take(MOST_TITLE).collect()
}

fn text_of(file: &Blob) -> Result<String> {
    let known = [".md", ".markdown", ".txt"];
    let name = file.name.to_lowercase();
    let text = if file.size <= MOST_BYTES && known.iter().any(|end| name.ends_with(end)) {
        String::from_utf8(file.bytes()?).ok()
    } else {
        None
    };
    text.ok_or_else(|| {
        refuse(
            &format!(
                "{} is not a Markdown file, or it is larger than 512 KB",
                file.name
            ),
            &format!(
                "{} ist keine Markdown-Datei oder größer als 512 KB",
                file.name
            ),
        )
    })
}

pub fn markdown(access: &Access, space: Id, files: &[Blob]) -> Result<Vec<Id>> {
    let place = Place {
        space,
        parent: None,
    };
    pages::require_place(access, place)?;
    let mut made = Vec::new();
    for file in files {
        let mut found = reader::read(text_of(file)?.trim_start_matches('\u{feff}'));
        let title = title_of(&file.name, &mut found);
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
    acloud::live::changed(Subject::new("space", space))?;
    Ok(made)
}
