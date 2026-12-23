use acloud::ErrorKind;
use acloud::files;
use acloud::pages::{Answer, show};
use acloud::prelude::*;

use crate::{Opened, model};

const SHOWN: u32 = 100;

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
}

pub fn screen() -> Result<Answer> {
    let recent = Opened::query()
        .filter(Opened::PERSON.eq(me()?.id))
        .order_by_desc("pinned")
        .order_by_desc("seen")
        .page(Page {
            limit: SHOWN,
            ..Page::default()
        })
        .all()?
        .into_iter()
        .map(|opened| Recent {
            file: opened.file,
            name: opened.name,
            seen: opened.seen,
            pinned: opened.pinned,
        })
        .collect();
    show(&Start { recent })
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
