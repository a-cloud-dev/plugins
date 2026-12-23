use acloud::ErrorKind;
use acloud::files;
use acloud::pages::{Answer, show};
use acloud::prelude::*;

use crate::{Kind, Opened, model};

const SHOWN: u32 = 100;

#[data]
pub struct Recent {
    pub file: String,
    pub name: String,
    pub kind: String,
    pub seen: Timestamp,
    pub pinned: bool,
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
    pub folder: Option<Folder>,
}

pub fn screen(kind: Option<Kind>) -> Result<Answer> {
    let mut query = Opened::query().filter(Opened::PERSON.eq(me()?.id));
    if let Some(kind) = kind {
        query = query.filter(Opened::KIND.eq(kind.key()));
    }
    let recent = query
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
            kind: opened.kind,
            seen: opened.seen,
            pinned: opened.pinned,
        })
        .collect();
    show(&Start {
        kind: kind.map(|kind| kind.key().to_owned()),
        recent,
        folder: writable_place()?,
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
