use acloud::blobs::Blob;
use acloud::prelude::*;
use lopdf::{Document, ObjectId};

mod encodings;
mod font;
mod leaf;
mod lines;
mod meanings;
mod names;
mod tokens;

use leaf::Reader;

const MOST_BYTES: u64 = 25 * 1024 * 1024;
const MOST_LEAVES: usize = 1000;

pub const AT_ONCE: usize = 8;

fn whole(text: &str) -> String {
    text.replace('\u{fb00}', "ff")
        .replace('\u{fb01}', "fi")
        .replace('\u{fb02}', "fl")
        .replace('\u{fb03}', "ffi")
        .replace('\u{fb04}', "ffl")
        .replace(['\u{ad}', '\0'], "")
}

pub fn is_one(file: &Blob) -> bool {
    file.name.to_lowercase().ends_with(".pdf")
}

pub fn text(file: &Blob, from: usize) -> Result<Option<String>> {
    if file.size > MOST_BYTES || from >= MOST_LEAVES {
        return Ok(None);
    }
    let Ok(mut document) = Document::load_mem(&file.bytes()?) else {
        return Ok(None);
    };
    if document.is_encrypted() && document.decrypt("").is_err() {
        return Ok(None);
    }
    let leaves: Vec<ObjectId> = document.page_iter().skip(from).take(AT_ONCE).collect();
    if leaves.is_empty() {
        return Ok(None);
    }
    let mut reader = Reader::new(&document);
    let text: String = leaves.into_iter().map(|leaf| reader.leaf(leaf)).collect();
    Ok(Some(whole(&text)))
}
