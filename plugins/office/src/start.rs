use std::cmp::Reverse;

use acloud::ErrorKind;
use acloud::files;
use acloud::pages::{Answer, show};
use acloud::prelude::*;

use crate::{Kind, Opened, model};

const STEP: u32 = 100;
const MOST: u32 = 1000;

#[data]
pub struct Recent {
    pub file: String,
    pub name: String,
    pub kind: String,
    pub seen: Timestamp,
    pub pinned: bool,
}

impl From<Opened> for Recent {
    fn from(opened: Opened) -> Self {
        Self {
            file: opened.file,
            name: opened.name,
            kind: opened.kind,
            seen: opened.seen,
            pinned: opened.pinned,
        }
    }
}

#[data]
pub struct Found {
    pub recent: Vec<Recent>,
    pub more: bool,
}

#[data]
pub struct Folder {
    pub id: String,
    pub name: String,
}

#[acloud::view]
pub struct Start {
    pub kind: Option<String>,
    pub recent: Vec<Recent>,
    pub more: bool,
    pub folder: Option<Folder>,
}

pub fn screen(kind: Option<Kind>) -> Result<Answer> {
    let Found { recent, more } = found(kind, "", STEP)?;
    show(&Start {
        kind: kind.map(|kind| kind.key().to_owned()),
        recent,
        more,
        folder: writable_place()?,
    })
}

pub fn found(kind: Option<Kind>, words: &str, limit: u32) -> Result<Found> {
    let limit = limit.clamp(1, MOST);
    let mut recent = model::recent(kind.map(Kind::key), words, limit + 1)?;
    let more = recent.len() > limit as usize;
    recent.truncate(limit as usize);
    let mut recent = model::only_there(recent, |held| &held.file)?;
    recent.sort_by_key(|held| Reverse((held.pinned, held.seen)));
    Ok(Found {
        recent: recent.into_iter().map(Recent::from).collect(),
        more: more && limit < MOST,
    })
}

fn writable_place() -> Result<Option<Folder>> {
    let Some(folder) = model::place()? else {
        return Ok(None);
    };
    match files::get(&folder) {
        Ok(entry) if entry.writable => Ok(Some(Folder {
            id: entry.id,
            name: entry.name,
        })),
        Ok(_) => Ok(None),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied) => Ok(None),
        Err(error) => Err(error),
    }
}
