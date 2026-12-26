use std::collections::{BTreeSet, HashSet};

use acloud::files::{self, Entry};
use acloud::pages::{self, Answer, Presentation, show};
use acloud::prelude::*;
use acloud::{ErrorKind, blobs, blobs::Blob};

use crate::{Kind, model, names, templates};

const NAMES_TRIED: usize = 50;
const EXPORTS: &[&str] = &[
    "pdf", "docx", "odt", "rtf", "html", "md", "txt", "xlsx", "csv", "tsv", "pptx",
];

const MOST_OPTIONS: usize = 200_000;
const LONGEST_WORD: usize = 64;
const WORDS: &str = "words";

#[data]
#[derive(Default)]
struct Vocabulary {
    words: BTreeSet<String>,
}

#[acloud::view]
pub struct Editor {
    pub file: String,
    pub name: String,
    pub kind: String,
    pub version: String,
    pub size: u64,
    pub writable: bool,
    pub person: String,
    pub options: String,
    pub words: String,
    pub at: String,
}

#[data]
pub struct Saved {
    pub version: Option<String>,
    pub conflict: bool,
}

#[data]
pub struct Now {
    pub name: String,
    pub version: String,
}

pub fn openable(file: &str) -> Result<Entry> {
    let entry = files::get(file)?;
    if entry.is_folder() || Kind::of(&entry.name).is_none() {
        return Err(Error::invalid("Office cannot open this kind of file"));
    }
    Ok(entry)
}

pub fn now(file: &str) -> Result<Now> {
    let Entry { name, version, .. } = openable(file)?;
    Ok(Now { name, version })
}

pub fn screen(file: &str, at: &str) -> Result<Answer> {
    let entry = openable(file)?;
    let kind = Kind::of(&entry.name);
    let options = kind
        .map(|kind| model::options(kind.key()))
        .transpose()?
        .unwrap_or_default();
    let answer = show(&Editor {
        file: entry.id.clone(),
        name: entry.name,
        kind: kind.map_or("", Kind::key).to_owned(),
        version: entry.version,
        size: entry.size,
        writable: entry.writable,
        person: me()?.name,
        options,
        words: model::options(WORDS)?,
        at: at.to_owned(),
    })?;
    Ok(answer.drive_file("content", &entry.id, Presentation::Download))
}

pub fn keep_options(kind: Kind, content: &str) -> Result<()> {
    let read = acloud::serde_json::from_str::<acloud::serde_json::Value>(content);
    if content.len() > MOST_OPTIONS || !read.is_ok_and(|options| options.is_object()) {
        return Err(Error::invalid("these options cannot be kept"));
    }
    model::keep_options(kind.key(), content)
}

pub fn learn(word: &str, known: bool) -> Result<()> {
    if word.is_empty() || word.chars().count() > LONGEST_WORD || word.contains(char::is_whitespace)
    {
        return Err(Error::invalid("this is not a word"));
    }
    let kept = model::options(WORDS)?;
    let mut own: Vocabulary = acloud::serde_json::from_str(&kept).unwrap_or_default();
    if known {
        own.words.insert(word.to_owned());
    } else {
        own.words.remove(word);
    }
    let content = acloud::serde_json::to_string(&own)
        .map_err(|_| Error::invalid("this word cannot be kept"))?;
    if content.len() > MOST_OPTIONS {
        return Err(Error::invalid("the dictionary is full"));
    }
    model::keep_options(WORDS, &content)
}

fn sent() -> Result<Blob> {
    pages::files()
        .into_iter()
        .next()
        .ok_or_else(|| Error::invalid("the content is missing"))
}

pub fn save(file: &str, version: &str) -> Result<Saved> {
    openable(file)?;
    let sent = sent()?;
    match files::autosave(file, &sent, version) {
        Ok(entry) => Ok(Saved {
            version: Some(entry.version),
            conflict: false,
        }),
        Err(error) if error.kind() == ErrorKind::Conflict => {
            sent.release()?;
            Ok(Saved {
                version: None,
                conflict: true,
            })
        }
        Err(error) => Err(error),
    }
}

fn target(folder: Option<String>) -> Result<String> {
    folder
        .map_or_else(model::place, |folder| Ok(Some(folder)))?
        .ok_or_else(|| Error::invalid("choose a folder"))
}

fn create_in(folder: &str, wanted: &str, extension: &str, content: &Blob) -> Result<Entry> {
    let mut taken: HashSet<String> = files::all(Some(folder))?
        .into_iter()
        .map(|entry| entry.name.to_lowercase())
        .collect();
    let mut tries = 1;
    let entry = loop {
        let name = names::free(&taken, wanted, extension);
        match files::create(folder, &name, content) {
            Err(error) if error.kind() == ErrorKind::Conflict && tries < NAMES_TRIED => {
                taken.insert(name.to_lowercase());
                tries += 1;
            }
            done => break done?,
        }
    };
    model::keep_place(folder)?;
    Ok(entry)
}

fn put(folder: &str, wanted: &str, extension: &str, content: &Blob) -> Result<Entry> {
    let entry = create_in(folder, wanted, extension, content)?;
    model::remember(&entry)?;
    Ok(entry)
}

pub fn create(
    kind: Kind,
    template: Option<&str>,
    name: Option<String>,
    folder: Option<String>,
    german: bool,
) -> Result<Entry> {
    let folder = target(folder)?;
    let bytes = templates::content(kind, template, german)
        .ok_or_else(|| Error::invalid("there is no such template"))?;
    let name = titled(name, kind.untitled(german));
    let mut upload = blobs::create(&format!("{name}.{}", kind.extension()), kind.media_type())?;
    upload.write(bytes)?;
    put(&folder, &name, kind.extension(), &upload.finish()?)
}

fn writable(extension: &str) -> Result<()> {
    if EXPORTS.contains(&extension) {
        Ok(())
    } else {
        Err(Error::invalid("Office cannot write this kind of file"))
    }
}

fn titled(name: Option<String>, stem: &str) -> String {
    name.map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| stem.to_owned())
}

pub fn copy(
    file: &str,
    folder: Option<String>,
    extension: Option<String>,
    name: Option<String>,
) -> Result<Entry> {
    let entry = openable(file)?;
    let (stem, held) = entry.name.rsplit_once('.').unwrap_or((&entry.name, ""));
    let extension = extension.filter(|extension| !extension.is_empty());
    if let Some(extension) = &extension {
        writable(extension)?;
    }
    let extension = extension.as_deref().unwrap_or(held);
    put(&target(folder)?, &titled(name, stem), extension, &sent()?)
}

pub fn export(
    file: &str,
    extension: &str,
    folder: Option<String>,
    name: Option<String>,
) -> Result<Entry> {
    let entry = openable(file)?;
    writable(extension)?;
    let stem = entry
        .name
        .rsplit_once('.')
        .map_or(&*entry.name, |(stem, _)| stem);
    create_in(&target(folder)?, &titled(name, stem), extension, &sent()?)
}

pub fn choose_place(folder: &str) -> Result<()> {
    if !files::get(folder)?.is_folder() {
        return Err(Error::invalid("choose a folder"));
    }
    model::keep_place(folder)
}
