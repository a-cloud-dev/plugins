use std::collections::{BTreeMap, HashSet};

use acloud::files::{self, Entry};
use acloud::pages::{self, Answer, Presentation, show};
use acloud::prelude::*;
use acloud::{ErrorKind, blobs::Blob};

use crate::stamps::{self, OwnStamp};
use crate::{habits, model, names, start};

const EXPORTS: &[&str] = &[
    "pdf", "docx", "xlsx", "pptx", "html", "rtf", "md", "txt", "csv", "xfdf", "png",
];
const ADDABLE: &[&str] = &["pdf", "png", "jpg", "jpeg"];
const MOST_AT_ONCE: usize = 500;
const LONGEST_SIGNATURE: usize = 200_000;

#[data]
pub struct Added {
    pub file: String,
    pub name: String,
}

#[acloud::view]
pub struct Editor {
    pub file: String,
    pub name: String,
    pub version: String,
    pub size: u64,
    pub writable: bool,
    pub person: String,
    pub signature: Option<String>,
    pub stamps: Vec<OwnStamp>,
    pub habits: BTreeMap<String, String>,
    pub added: Option<Added>,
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

fn added(file: &str) -> Result<Added> {
    let entry = files::get(file)?;
    let kind = parts(&entry.name).1.to_lowercase();
    if entry.is_folder() || !ADDABLE.contains(&kind.as_str()) {
        return Err(Error::invalid("only PDF files and pictures can be added"));
    }
    Ok(Added {
        file: entry.id,
        name: entry.name,
    })
}

pub fn keep_signature(drawing: Option<&str>) -> Result<()> {
    if drawing.is_some_and(|drawing| drawing.is_empty() || drawing.len() > LONGEST_SIGNATURE) {
        return Err(Error::invalid("this signature cannot be kept"));
    }
    model::keep_signature(drawing)
}

pub fn screen(file: &str, other: Option<&str>) -> Result<Answer> {
    let entry = openable(file)?;
    let added = other.map(added).transpose()?;
    let beside = added.as_ref().map(|added| added.file.clone());
    let answer = show(&Editor {
        file: entry.id.clone(),
        name: entry.name,
        version: entry.version,
        size: entry.size,
        writable: entry.writable,
        person: me()?.name,
        signature: model::signature()?,
        stamps: stamps::kept()?,
        habits: habits::kept()?,
        added,
    })?;
    let answer = answer.drive_file("content", &entry.id, Presentation::Download);
    Ok(match beside {
        Some(file) => answer.drive_file("added", &file, Presentation::Download),
        None => answer,
    })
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
