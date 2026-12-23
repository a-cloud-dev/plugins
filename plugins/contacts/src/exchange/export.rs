use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use super::sheet;
use crate::books::Books;
use crate::change;
use crate::language::refuse;
use crate::list::{self, ListQuery};
use crate::vcard::{self, Fields};

const AT_ONCE: usize = 100;

#[acloud::data]
#[derive(Clone, Default)]
pub struct Wanted {
    #[serde(default)]
    pub ids: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub book: String,
    #[serde(default)]
    pub format: String,
}

pub struct Export {
    pub file: Blob,
    pub count: usize,
}

pub fn chosen(books: &Books, wanted: &Wanted) -> Result<Vec<Id>> {
    if !wanted.ids.is_empty() {
        let ids = wanted
            .ids
            .split(',')
            .filter_map(|id| id.parse::<i64>().ok());
        return Ok(ids.map(Id::from).collect());
    }
    list::every_id(
        books,
        &ListQuery {
            label: wanted.label.clone(),
            book: wanted.book.clone(),
            ..ListQuery::default()
        },
    )
}

fn as_table(books: &Books, ids: &[Id], write: fn(&[Fields]) -> String) -> Result<(Vec<u8>, usize)> {
    let mut all = Vec::new();
    for some in ids.chunks(AT_ONCE) {
        for held in change::held(books, some)? {
            all.extend(held.node().ok().as_ref().map(vcard::fields));
        }
    }
    let text = format!("\u{feff}{}", write(&all));
    Ok((text.into_bytes(), all.len()))
}

pub fn write(books: &Books, wanted: &Wanted) -> Result<Export> {
    let ids = chosen(books, wanted)?;
    if ids.is_empty() {
        return Err(refuse(
            "There is nothing to export",
            "Es gibt nichts zu exportieren",
        ));
    }
    let table = match wanted.format.as_str() {
        "google" => Some(sheet::google as fn(&[Fields]) -> String),
        "outlook" => Some(sheet::outlook as fn(&[Fields]) -> String),
        _ => None,
    };
    if let Some(table) = table {
        let (bytes, count) = as_table(books, &ids, table)?;
        let file = blobs::store("contacts.csv", "text/csv", &bytes)?;
        return Ok(Export { file, count });
    }
    let mut upload = blobs::create("contacts.vcf", "text/vcard")?;
    let mut count = 0;
    for some in ids.chunks(AT_ONCE) {
        for held in change::held(books, some)? {
            let Ok(node) = held.node() else {
                continue;
            };
            upload.write(change::whole(&node, held.old.photo)?.as_bytes())?;
            count += 1;
        }
    }
    let file = upload.finish()?;
    Ok(Export { file, count })
}
