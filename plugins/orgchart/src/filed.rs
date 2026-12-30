use acloud::blobs::Blob;
use acloud::files::{self, Entry};
use acloud::pages;
use acloud::prelude::*;
use acloud::{ErrorKind, db};

use crate::access::Reach;
use crate::export;
use crate::language::refuse;
use crate::tables::Filed;
use crate::text;

const MOST_NAMES: usize = 50;
const MOST_LETTERS: usize = 100;
const KEPT: &str = r#"INSERT INTO "filed" ("chart", "person", "kind", "folder", "file", "name")
    VALUES ($1, $2, $3, $4, $5, $6)
    ON CONFLICT ("chart", "person", "kind") DO UPDATE SET "folder" = $4, "file" = $5, "name" = $6"#;

#[data]
#[derive(Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Csv,
    Pdf,
    Png,
}

#[data]
pub struct FileInput {
    pub kind: Kind,
    #[serde(default)]
    pub folder: Option<String>,
}

#[data]
pub struct InFiles {
    pub kind: String,
    pub file: String,
    pub name: String,
}

impl Kind {
    const fn ending(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Pdf => "pdf",
            Self::Png => "png",
        }
    }

    const fn begin(self) -> &'static [u8] {
        match self {
            Self::Csv => b"",
            Self::Pdf => b"%PDF-",
            Self::Png => b"\x89PNG",
        }
    }
}

pub fn content(reach: &Reach, kind: Kind) -> Result<Blob> {
    if kind == Kind::Csv {
        return export::list(reach);
    }
    let mut sent = pages::files();
    let Some(mut blob) = sent.pop() else {
        return Err(Error::invalid("a file is missing"));
    };
    if !blob.read(0, 8)?.starts_with(kind.begin()) {
        return Err(Error::invalid("this is another kind of file"));
    }
    blob.name = name(reach, kind);
    Ok(blob)
}

pub fn name(reach: &Reach, kind: Kind) -> String {
    let is_barred = |sign: char| sign.is_control() || "/\\:*?\"<>|".contains(sign);
    let plain = reach.chart.name.replace(is_barred, "-");
    let plain = text::cut(plain.trim_matches(['.', ' ']), MOST_LETTERS);
    let plain = if plain.is_empty() { "chart" } else { &plain };
    format!("{plain}.{}", kind.ending())
}

fn mine(reach: &Reach) -> Result<Vec<Filed>> {
    Filed::query()
        .filter(Filed::CHART.eq(reach.chart.id))
        .filter(Filed::PERSON.eq(reach.me.id.clone()))
        .page(Page::default())
        .all()
}

pub fn all(reach: &Reach) -> Result<Vec<InFiles>> {
    let shown = mine(reach)?.into_iter().map(|row| InFiles {
        kind: row.kind,
        file: row.file,
        name: row.name,
    });
    Ok(shown.collect())
}

fn is_out_of_reach(error: &Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied)
}

fn made_in(folder: &str, name: &str, blob: &Blob) -> Result<Entry> {
    let (stem, ending) = name.rsplit_once('.').unwrap_or((name, ""));
    for at in 1..=MOST_NAMES {
        let free = if at == 1 {
            name.to_owned()
        } else {
            format!("{stem} {at}.{ending}")
        };
        match files::create(folder, &free, blob) {
            Err(error) if error.kind() == ErrorKind::Conflict => {}
            Err(error) if is_out_of_reach(&error) => {
                return Err(refuse(
                    "This folder is not there any more, or you may not write into it",
                    "Diesen Ordner gibt es nicht mehr, oder du darfst dort nichts ablegen",
                ));
            }
            made => return made,
        }
    }
    Err(refuse(
        "There are too many files with this name",
        "Es gibt zu viele Dateien mit diesem Namen",
    ))
}

fn anew(reach: &Reach, kind: Kind, blob: &Blob) -> Result<Option<(String, Entry)>> {
    let known = mine(reach)?;
    if let Some(before) = known.iter().find(|one| one.kind == kind.ending()) {
        match files::get(&before.file).and_then(|entry| entry.replace(blob)) {
            Err(error) if is_out_of_reach(&error) => {}
            made => return Ok(Some((before.folder.clone(), made?))),
        }
    }
    for Filed { folder, .. } in known {
        if files::get(&folder).is_ok_and(|entry| entry.writable) {
            let entry = made_in(&folder, &name(reach, kind), blob)?;
            return Ok(Some((folder, entry)));
        }
    }
    Ok(None)
}

pub fn keep(reach: &Reach, input: &FileInput) -> Result<bool> {
    let blob = content(reach, input.kind)?;
    let made = match &input.folder {
        Some(folder) => {
            let entry = made_in(folder, &name(reach, input.kind), &blob)?;
            Some((folder.clone(), entry))
        }
        None => anew(reach, input.kind, &blob)?,
    };
    let Some((folder, entry)) = made else {
        return Ok(false);
    };
    db::statement(KEPT)
        .bind(reach.chart.id)
        .bind(reach.me.id.clone())
        .bind(input.kind.ending().to_owned())
        .bind(folder)
        .bind(entry.id)
        .bind(entry.name)
        .execute()?;
    Ok(true)
}

pub fn forget(person: &str) -> Result<()> {
    db::statement(r#"DELETE FROM "filed" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}
