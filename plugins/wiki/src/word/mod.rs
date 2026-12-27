mod body;
mod notes;
mod parts;
mod remarks;
mod table;
pub mod xml;

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufReader, Read};

use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::document::children;
use crate::pixels;
use crate::transfer::{Archive, Shown, last, media_type, open_archive, settle_with};
use crate::webpage::{self, FILE};

pub use remarks::{MOST as MOST_REMARKS, Remark};

const MOST_TEXT: u64 = 64 * 1024 * 1024;
const MOST_SMALL: u64 = 4 * 1024 * 1024;
const MOST_PICTURE: u64 = 25 * 1024 * 1024;
const MOST_PICTURES: usize = 200;

pub struct Word {
    pub blocks: Vec<Value>,
    pub pictures: Vec<Blob>,
    pub remarks: Vec<Remark>,
}

pub enum Outcome {
    Unreadable,
    TooLong,
    Read(Word),
}

fn html(archive: &Archive) -> Option<body::Written> {
    let text = BufReader::new(archive.stream("word/document.xml")?.take(MOST_TEXT));
    let small = |name: &str| archive.text(name, MOST_SMALL).unwrap_or_default();
    let parts = parts::Parts {
        styles: parts::styles(&small("word/styles.xml")),
        numbered: parts::numbered(&small("word/numbering.xml")),
        targets: parts::targets(&small("word/_rels/document.xml.rels")),
    };
    let mut written = body::write(text, &parts);
    if written.notes.is_empty() {
        return Some(written);
    }
    let mut known = BTreeMap::new();
    for kind in ["footnote", "endnote"] {
        notes::read(kind, &small(&format!("word/{kind}s.xml")), &mut known);
    }
    let list = notes::list(&written.notes, &known);
    written.html.push_str(&list);
    Some(written)
}

fn pictures_in(node: &Value, into: &mut BTreeSet<String>) {
    if node["type"] == "image" {
        into.extend(node["attrs"]["src"].as_str().map(str::to_owned));
    }
    for child in children(node) {
        pictures_in(child, into);
    }
}

pub fn read(file: &Blob) -> Result<Outcome> {
    let Some(mut archive) = open_archive(&file.id)? else {
        return Ok(Outcome::Unreadable);
    };
    let Some(written) = html(&archive) else {
        return Ok(Outcome::Unreadable);
    };
    if written.is_too_long {
        return Ok(Outcome::TooLong);
    }
    let mut blocks = webpage::read(&written.html).blocks;
    let mut sources = BTreeSet::new();
    for block in &blocks {
        pictures_in(block, &mut sources);
    }
    let mut known = BTreeMap::new();
    let mut pictures = Vec::new();
    for source in sources.into_iter().take(MOST_PICTURES) {
        let path = source.strip_prefix(FILE).unwrap_or(&source);
        let kind = media_type(path);
        if !crate::attachments::is_picture(kind) {
            continue;
        }
        if let Some(blob) = archive.blob(path, last(path), kind, MOST_PICTURE)? {
            known.insert(
                source,
                Some(Shown {
                    blob: blob.id.clone(),
                    pixels: pixels::of(&blob),
                }),
            );
            pictures.push(blob);
        }
    }
    settle_with(&mut blocks, known);
    let small = |name: &str| archive.text(name, MOST_SMALL).unwrap_or_default();
    let threads = small("word/commentsExtended.xml");
    let remarks = remarks::read(&small("word/comments.xml"), &threads, &written.quotes);
    Ok(Outcome::Read(Word {
        blocks,
        pictures,
        remarks,
    }))
}
