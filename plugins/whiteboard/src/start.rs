use std::cmp::Reverse;

use acloud::ErrorKind;
use acloud::files;
use acloud::pages::{Answer, show};
use acloud::prelude::*;

use crate::{gone, model};

const SHOWN: i64 = 100;

#[data]
pub struct Recent {
    pub file: String,
    pub name: String,
    pub seen: Timestamp,
    pub pinned: bool,
}

#[acloud::view]
pub struct Start {
    pub recent: Vec<Recent>,
    pub words: String,
    pub pinned: bool,
}

pub fn screen(words: &str, pinned: bool) -> Result<Answer> {
    let mut held = model::found(words, pinned, SHOWN)?;
    held.sort_by_key(|held| Reverse((held.pinned, held.seen)));
    let names: Vec<String> = held.iter().map(|held| held.file.clone()).collect();
    let hidden = gone::hidden(&names)?;
    let recent = held
        .into_iter()
        .filter(|held| !hidden.contains(&held.file))
        .map(|held| Recent {
            file: held.file,
            name: held.name,
            seen: held.seen,
            pinned: held.pinned,
        })
        .collect();
    show(&Start {
        recent,
        words: words.to_owned(),
        pinned,
    })
}

pub fn writable_place() -> Result<Option<String>> {
    let Some(folder) = model::place()? else {
        return Ok(None);
    };
    match files::get(&folder) {
        Ok(entry) if entry.writable => Ok(Some(entry.id)),
        Ok(_) => Ok(None),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied) => Ok(None),
        Err(error) => Err(error),
    }
}
