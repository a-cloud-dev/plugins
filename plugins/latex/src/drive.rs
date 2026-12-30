use acloud::ErrorKind;
use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use crate::access::Held;
use crate::entries;
use crate::language::refuse;
use crate::projects;
use crate::tables::Project;

const MOST_NAMES: usize = 50;
const PART: u32 = 1024 * 1024;
const MOST_LETTERS: usize = 150;

#[data]
pub struct InFiles {
    pub file: String,
    pub name: String,
}

fn gone() -> Error {
    refuse(
        "This file is not there any more, or it was taken back",
        "Diese Datei gibt es nicht mehr, oder sie wurde zurückgenommen",
    )
}

fn opened(file: &str) -> Result<Blob> {
    let is_missing = |error: &Error| error.kind() == ErrorKind::NotFound;
    let entry =
        files::get(file).map_err(|error| if is_missing(&error) { gone() } else { error })?;
    let mut blob = entry.open()?;
    blob.name = entry.name;
    Ok(blob)
}

pub fn name_of(file: &str) -> Result<String> {
    Ok(files::get(file)?.name)
}

pub fn copied(file: &str) -> Result<Blob> {
    let blob = opened(file)?;
    entries::fits(blob.size)?;
    let mut copy = blobs::create(&blob.name, &blob.media_type)?;
    let mut at = 0;
    while at < blob.size {
        let part = blob.read(at, PART)?;
        if part.is_empty() {
            break;
        }
        copy.write(&part)?;
        at += u64::try_from(part.len())?;
    }
    copy.finish()
}

pub fn begin(file: &str) -> Result<(Project, usize)> {
    let blob = opened(file)?;
    let is_zip = blob.name.to_lowercase().ends_with(".zip");
    if is_zip || projects::is_document(&blob.name) {
        projects::from_file(blob)
    } else {
        projects::from_text(&blob).map(|project| (project, 0))
    }
}

pub fn kept(held: &Held) -> Result<Option<InFiles>> {
    let found: Option<(String, String)> =
        statement("SELECT file, name FROM kept_pdf WHERE project = $1 AND person = $2")
            .bind(held.project.id)
            .bind(held.me.clone())
            .one()?;
    Ok(found.map(|(file, name)| InFiles { file, name }))
}

fn made_in(folder: &str, title: &str, pdf: &Blob) -> Result<files::Entry> {
    let title: String = title
        .chars()
        .map(|sign| {
            if sign.is_control() || "/\\:*?\"<>|".contains(sign) {
                '-'
            } else {
                sign
            }
        })
        .take(MOST_LETTERS)
        .collect();
    let title = title.trim().trim_matches('.');
    for at in 1..=MOST_NAMES {
        let name = if at == 1 {
            format!("{title}.pdf")
        } else {
            format!("{title} {at}.pdf")
        };
        match files::create(folder, &name, pdf) {
            Err(error) if error.kind() == ErrorKind::Conflict => {}
            Err(error) if error.kind() == ErrorKind::NotFound => return Err(gone()),
            made => return made,
        }
    }
    Err(refuse(
        "There are too many files with this name",
        "Es gibt zu viele Dateien mit diesem Namen",
    ))
}

pub fn keep(held: &Held, folder: Option<&str>, pdf: &Blob) -> Result<bool> {
    let entry = if let Some(folder) = folder {
        made_in(folder, &held.project.title, pdf)?
    } else {
        let Some(before) = kept(held)? else {
            return Ok(false);
        };
        match files::get(&before.file).and_then(|entry| entry.replace(pdf)) {
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied) => {
                return Ok(false);
            }
            made => made?,
        }
    };
    statement(
        "INSERT INTO kept_pdf (project, person, file, name) VALUES ($1, $2, $3, $4)
         ON CONFLICT (project, person) DO UPDATE SET file = $3, name = $4",
    )
    .bind(held.project.id)
    .bind(held.me.clone())
    .bind(entry.id)
    .bind(entry.name)
    .execute()?;
    Ok(true)
}
