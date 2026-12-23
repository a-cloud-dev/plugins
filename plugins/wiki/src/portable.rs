use acloud::blobs::Blob;
use acloud::prelude::*;
use pdf_extract::{Document, PlainTextOutput, output_doc_page};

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
    let Ok(document) = Document::load_mem(&file.bytes()?) else {
        return Ok(None);
    };
    let leaves: Vec<u32> = document.get_pages().into_keys().collect();
    let some: Vec<u32> = leaves.into_iter().skip(from).take(AT_ONCE).collect();
    if some.is_empty() {
        return Ok(None);
    }
    let mut text = String::new();
    for leaf in some {
        let mut output = PlainTextOutput::new(&mut text);
        if output_doc_page(&document, &mut output, leaf).is_err() {
            text.push(' ');
        }
    }
    Ok(Some(whole(&text)))
}
