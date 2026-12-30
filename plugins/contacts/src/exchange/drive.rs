use std::io::BufRead;

use acloud::ErrorKind;
use acloud::blobs::{self, Blob};
use acloud::files::{self, Entry};
use acloud::prelude::*;

use super::export;
use crate::language::refuse;

const NAMES_TRIED: u32 = 50;
pub const MOST_BYTES: u64 = 25 * 1024 * 1024;

#[acloud::data]
pub struct Saved {
    pub node: String,
    pub name: String,
    pub folder: String,
}

fn copied(file: &Blob) -> Result<Blob> {
    let mut source = file.reader();
    let mut copy = blobs::create(&file.name, &file.media_type)?;
    loop {
        let part = source.fill_buf()?;
        let length = part.len();
        if length == 0 {
            return copy.finish();
        }
        copy.write(part)?;
        source.consume(length);
    }
}

fn is_away(error: &Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied)
}

pub fn too_large() -> Error {
    refuse(
        "The file can have at most 25 MB, or 8 MB in the encoding UTF-16",
        "Die Datei darf höchstens 25 MB haben, in der Kodierung UTF-16 höchstens 8 MB",
    )
}

pub fn take(id: &str) -> Result<Blob> {
    let away = |error: Error| {
        if is_away(&error) {
            refuse(
                "This file is not there any more, or not open to you",
                "Diese Datei gibt es nicht mehr, oder du darfst sie nicht öffnen",
            )
        } else {
            error
        }
    };
    let file = files::open(id).map_err(away)?;
    if file.size > MOST_BYTES {
        return Err(too_large());
    }
    copied(&file)
}

fn numbered(name: &str, number: u32) -> String {
    match name.rsplit_once('.') {
        Some((stem, end)) => format!("{stem} ({number}).{end}"),
        None => format!("{name} ({number})"),
    }
}

fn put(folder: &str, content: &Blob) -> Result<Entry> {
    let mut free = content.name.clone();
    for number in 2..=NAMES_TRIED {
        match files::create(folder, &free, content) {
            Err(error) if error.kind() == ErrorKind::Conflict => {
                free = numbered(&content.name, number);
            }
            made => return made,
        }
    }
    files::create(folder, &free, content)
}

pub fn save(export: Id, folder: &str) -> Result<Saved> {
    let (_, file) = export::state(export)?;
    let file = file.ok_or_else(|| Error::invalid("this export is not ready"))?;
    let away = |error: Error| {
        if is_away(&error) {
            refuse(
                "Contacts may not write to this folder. Choose another one",
                "In diesen Ordner darf Kontakte nicht schreiben. Wähle einen anderen",
            )
        } else {
            error
        }
    };
    let into = files::get(folder).map_err(away)?;
    let made = put(folder, &copied(&file)?).map_err(away)?;
    Ok(Saved {
        node: made.id,
        name: made.name,
        folder: into.name,
    })
}
