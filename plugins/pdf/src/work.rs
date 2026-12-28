use std::collections::{BTreeMap, HashSet};

use acloud::files::{self, Entry};
use acloud::pages::{self, Answer, Presentation, show};
use acloud::prelude::*;
use acloud::{
    ErrorKind,
    blobs::{self, Blob},
};

use crate::stamps::{self, OwnStamp};
use crate::tools::Tool;
use crate::{habits, model, names, start};

const EXPORTS: &[&str] = &[
    "pdf", "docx", "xlsx", "pptx", "html", "rtf", "md", "txt", "csv", "xfdf", "png",
];
const ADDABLE: &[&str] = &["pdf", "png", "jpg", "jpeg"];
const MOST_AT_ONCE: usize = 500;
const LONGEST_SIGNATURE: usize = 200_000;
const BLANK: &[u8] = include_bytes!("blank.pdf");
const MEDIA_TYPE: &str = "application/pdf";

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
    pub page: i32,
    pub writable: bool,
    pub person: String,
    pub signature: Option<String>,
    pub stamps: Vec<OwnStamp>,
    pub habits: BTreeMap<String, String>,
    pub added: Option<Added>,
    pub tool: Option<Tool>,
}

#[data]
#[derive(Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    Saved,
    Conflict,
    Refused,
    Whole,
    Later,
}

impl Outcome {
    fn of(refusal: ErrorKind, is_end: bool) -> Option<Self> {
        match refusal {
            ErrorKind::Conflict => Some(Self::Conflict),
            ErrorKind::Denied | ErrorKind::NotFound => Some(Self::Refused),
            ErrorKind::Limit => Some(Self::Later),
            ErrorKind::Invalid if is_end => Some(Self::Whole),
            _ => None,
        }
    }
}

#[data]
pub struct Saved {
    pub version: Option<String>,
    pub outcome: Outcome,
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

pub fn keep_page(file: &str, page: i32) -> Result<()> {
    if page < 0 {
        return Err(Error::invalid("this page does not exist"));
    }
    model::keep_page(&openable(file)?.id, page)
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

pub fn screen(file: &str, other: Option<&str>, tool: Option<Tool>) -> Result<Answer> {
    let entry = openable(file)?;
    let added = other.map(added).transpose()?;
    let beside = added.as_ref().map(|added| added.file.clone());
    let answer = show(&Editor {
        file: entry.id.clone(),
        name: entry.name,
        version: entry.version,
        size: entry.size,
        page: model::page(&entry.id)?,
        writable: entry.writable,
        person: me()?.name,
        signature: model::signature()?,
        stamps: stamps::kept()?,
        habits: habits::kept()?,
        added,
        tool,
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

pub fn save(file: &str, version: &str, kept: Option<u64>) -> Result<Saved> {
    let written = openable(file).and_then(|entry| match kept {
        Some(kept) => files::autosave_end(&entry.id, kept, &sent()?, version),
        None => files::autosave(&entry.id, &sent()?, version),
    });
    match written {
        Ok(entry) => Ok(Saved {
            version: Some(entry.version),
            outcome: Outcome::Saved,
        }),
        Err(error) => match Outcome::of(error.kind(), kept.is_some()) {
            Some(outcome) => Ok(Saved {
                version: None,
                outcome,
            }),
            None => Err(error),
        },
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

pub fn bring(folder: Option<String>) -> Result<Entry> {
    let sent = sent()?;
    let name = sent.name.clone();
    if !parts(&name).1.eq_ignore_ascii_case("pdf") {
        return Err(Error::invalid("only PDF files can be opened here"));
    }
    put(&name, folder, &sent)
}

pub fn create(name: &str, folder: Option<String>, from: Option<&str>) -> Result<Entry> {
    let content = match from {
        Some(file) => files::open(&openable(file)?.id)?,
        None => blobs::store("blank.pdf", MEDIA_TYPE, BLANK)?,
    };
    put(&format!("{name}.pdf"), folder, &content)
}

fn put(name: &str, folder: Option<String>, content: &Blob) -> Result<Entry> {
    let folder = target(folder)?;
    let (stem, extension) = parts(name);
    let name = names::free(&taken(&folder)?, stem, extension);
    let made = files::create(&folder, &name, content)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_whole_file_follows_only_where_it_can_succeed() {
        let after_an_end = |kind| Outcome::of(kind, true);

        assert_eq!(after_an_end(ErrorKind::Invalid), Some(Outcome::Whole));
        assert_eq!(after_an_end(ErrorKind::Limit), Some(Outcome::Later));
        assert_eq!(Outcome::of(ErrorKind::Limit, false), Some(Outcome::Later));
        assert_eq!(Outcome::of(ErrorKind::Invalid, false), None);
    }
}
