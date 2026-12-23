use std::collections::HashSet;

use acloud::files::{self, Entry};
use acloud::pages::{self, Answer, Presentation, show};
use acloud::prelude::*;
use acloud::{ErrorKind, blobs::Blob};

use crate::{model, names, start};

const EXPORTS: &[&str] = &[
    "pdf", "docx", "pptx", "html", "rtf", "md", "txt", "csv", "xfdf",
];
const MOST_AT_ONCE: usize = 500;

#[acloud::view]
pub struct Editor {
    pub file: String,
    pub name: String,
    pub version: String,
    pub size: u64,
    pub writable: bool,
    pub person: String,
}

#[data]
pub struct Saved {
    pub version: Option<String>,
    pub conflict: bool,
}

fn parts(name: &str) -> (&str, &str) {
    name.rsplit_once('.').unwrap_or((name, ""))
}

pub fn openable(file: &str) -> Result<Entry> {
    let entry = files::get(file)?;
    if entry.is_folder() || !parts(&entry.name).1.eq_ignore_ascii_case("pdf") {
        return Err(Error::invalid("only PDF files can be opened here"));
    }
    Ok(entry)
}

pub fn screen(file: &str) -> Result<Answer> {
    let entry = openable(file)?;
    let answer = show(&Editor {
        file: entry.id.clone(),
        name: entry.name,
        version: entry.version,
        size: entry.size,
        writable: entry.writable,
        person: me()?.name,
    })?;
    Ok(answer.drive_file("content", &entry.id, Presentation::Download))
}

fn sent() -> Result<Blob> {
    pages::files()
        .into_iter()
        .next()
        .ok_or_else(|| Error::invalid("the content is missing"))
}

pub fn save(file: &str, version: &str) -> Result<Saved> {
    openable(file)?;
    match files::autosave(file, &sent()?, version) {
        Ok(entry) => Ok(Saved {
            version: Some(entry.version),
            conflict: false,
        }),
        Err(error) if error.kind() == ErrorKind::Conflict => Ok(Saved {
            version: None,
            conflict: true,
        }),
        Err(error) => Err(error),
    }
}

fn target(folder: Option<String>) -> Result<String> {
    folder
        .map_or_else(start::writable_place, |folder| Ok(Some(folder)))?
        .ok_or_else(|| Error::invalid("choose a folder"))
}

fn taken(folder: &str) -> Result<HashSet<String>> {
    Ok(files::all(Some(folder))?
        .into_iter()
        .map(|entry| entry.name.to_lowercase())
        .collect())
}

pub fn copy(file: &str, folder: Option<String>) -> Result<Entry> {
    let entry = openable(file)?;
    let folder = target(folder)?;
    let (stem, extension) = parts(&entry.name);
    let name = names::free(&taken(&folder)?, stem, extension);
    let made = files::create(&folder, &name, &sent()?)?;
    model::keep_place(&folder)?;
    model::remember(&made)?;
    Ok(made)
}

pub fn export(file: &str, wanted: &[String], folder: Option<String>) -> Result<Vec<String>> {
    openable(file)?;
    let contents = pages::files();
    if contents.is_empty() || contents.len() != wanted.len() || contents.len() > MOST_AT_ONCE {
        return Err(Error::invalid("the content is missing"));
    }
    let folder = target(folder)?;
    let mut taken = taken(&folder)?;
    let mut made = Vec::with_capacity(contents.len());
    for (name, content) in wanted.iter().zip(&contents) {
        let (stem, extension) = parts(name);
        if stem.is_empty() || !EXPORTS.contains(&extension) {
            return Err(Error::invalid("this kind of file cannot be written"));
        }
        let free = names::free(&taken, stem, extension);
        taken.insert(free.to_lowercase());
        made.push(files::create(&folder, &free, content)?.name);
    }
    model::keep_place(&folder)?;
    Ok(made)
}
