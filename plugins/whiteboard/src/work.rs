use std::collections::HashSet;

use acloud::ErrorKind;
use acloud::blobs::{self, Blob};
use acloud::files::{self, Entry};
use acloud::pages::{self, Answer, Presentation, show};
use acloud::prelude::*;

use crate::ballots::{self, Voting};
use crate::clocks::{self, Left};
use crate::remarks::{self, Shown};
use crate::{model, names, start, talk};

pub const EXTENSION: &str = "excalidraw";
const MEDIA_TYPE: &str = "application/json";
const BLANK: &[u8] = include_bytes!("../assets/blank.json");
const LARGEST_PICTURE: u64 = 12_000_000;
const LONGEST_KEY: usize = 40;
const EXPORTS: [&str; 3] = ["png", "svg", "pdf"];
const PICTURES: [&str; 8] = ["png", "jpg", "jpeg", "webp", "gif", "svg", "avif", "bmp"];

#[acloud::view]
pub struct Editor {
    pub file: String,
    pub name: String,
    pub version: String,
    pub writable: bool,
    pub person: String,
    pub me: String,
    pub pictures: Vec<String>,
    pub added: Option<Added>,
    pub remarks: Vec<Shown>,
    pub older: bool,
    pub thread: Option<Id>,
    pub voting: Option<Voting>,
    pub clock: Option<Left>,
    pub template: Option<String>,
}

#[derive(Default)]
pub struct Look<'a> {
    pub other: Option<&'a str>,
    pub template: Option<&'a str>,
    pub thread: Option<Id>,
}

#[data]
#[derive(Clone)]
pub struct Added {
    pub file: String,
    pub name: String,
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

pub fn plain_name(name: &str) -> &str {
    parts(name).0
}

pub fn openable(file: &str) -> Result<Entry> {
    let entry = files::get(file)?;
    if entry.is_folder() || !parts(&entry.name).1.eq_ignore_ascii_case(EXTENSION) {
        return Err(Error::invalid("only boards can be opened here"));
    }
    Ok(entry)
}

pub fn writable(file: &str) -> Result<Entry> {
    let entry = openable(file)?;
    if entry.writable {
        Ok(entry)
    } else {
        Err(Error::denied())
    }
}

fn added(file: &str) -> Result<Added> {
    let Entry { id, name, .. } = files::get(file)?;
    let ending = parts(&name).1.to_lowercase();
    if PICTURES.contains(&ending.as_str()) {
        Ok(Added { file: id, name })
    } else {
        Err(Error::invalid("only pictures can be put here"))
    }
}

pub fn screen(file: &str, look: Look) -> Result<Answer> {
    let entry = openable(file)?;
    let added = look.other.map(added).transpose()?;
    let person = me()?;
    let pictures = model::pictures(&entry.id)?;
    let remarks = if pages::wants("remarks") {
        remarks::shown(&entry.id, &person.id)?
    } else {
        Vec::new()
    };
    let voting = if pages::wants("voting") {
        ballots::shown(&entry.id, &person.id)?
    } else {
        None
    };
    let older = pages::wants("older") && remarks::has_older(&entry.id)?;
    let clock = clocks::shown(&entry.id)?;
    let answer = show(&Editor {
        file: entry.id.clone(),
        name: entry.name,
        version: entry.version,
        writable: entry.writable,
        person: person.name,
        me: person.id,
        pictures: pictures.iter().map(|held| held.key.clone()).collect(),
        added: added.clone(),
        remarks,
        thread: look.thread,
        older,
        voting,
        clock,
        template: look.template.map(str::to_owned),
    })?;
    let answer = answer
        .watch(
            talk::subject(&entry.id),
            &["remarks", "older", "voting", "clock"],
        )
        .drive_file("content", &entry.id, Presentation::Download);
    let answer = match &added {
        Some(added) => answer.drive_file("added", &added.file, Presentation::Download),
        None => answer,
    };
    Ok(pictures.iter().fold(answer, |answer, held| {
        answer.kept_file(
            &format!("picture {}", held.key),
            &held.blob,
            Presentation::Download,
        )
    }))
}

fn sent() -> Result<Blob> {
    pages::files()
        .into_iter()
        .next()
        .ok_or_else(|| Error::invalid("the content is missing"))
}

pub fn keep_picture(file: &str, key: &str) -> Result<()> {
    let entry = writable(file)?;
    let picture = sent()?;
    let is_plain = !key.is_empty()
        && key.len() <= LONGEST_KEY
        && key.bytes().all(|byte| byte.is_ascii_alphanumeric());
    if !is_plain || picture.size > LARGEST_PICTURE || !is_picture(&picture)? {
        return Err(Error::invalid("this picture cannot be kept"));
    }
    if model::keep_picture(&entry.id, key, &picture.id)? {
        picture.keep()?;
    }
    Ok(())
}

fn is_picture(blob: &Blob) -> Result<bool> {
    let first = blob.read(0, 12)?;
    Ok(first.starts_with(&[0x89, b'P', b'N', b'G'])
        || first.starts_with(&[0xff, 0xd8, 0xff])
        || (first.starts_with(b"RIFF") && first.ends_with(b"WEBP")))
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
    if !parts(&sent.name).1.eq_ignore_ascii_case(EXTENSION) {
        return Err(Error::invalid("only boards can be opened here"));
    }
    let name = sent.name.clone();
    put(parts(&name).0, folder, &sent)
}

pub fn create(name: &str, folder: Option<String>) -> Result<Entry> {
    put(
        name,
        folder,
        &blobs::store("board.excalidraw", MEDIA_TYPE, BLANK)?,
    )
}

fn put(stem: &str, folder: Option<String>, content: &Blob) -> Result<Entry> {
    let folder = target(folder)?;
    let name = names::free(&taken(&folder)?, stem, EXTENSION);
    let made = files::create(&folder, &name, content)?;
    model::keep_place(&folder)?;
    model::remember(&made)?;
    Ok(made)
}

pub fn export(file: &str, name: &str, ending: &str, folder: &str) -> Result<String> {
    openable(file)?;
    let content = sent()?;
    if name.trim().is_empty() || !EXPORTS.contains(&ending) {
        return Err(Error::invalid("this kind of file cannot be written"));
    }
    let free = names::free(&taken(folder)?, name.trim(), ending);
    Ok(files::create(folder, &free, &content)?.name)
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
