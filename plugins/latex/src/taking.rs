use std::collections::BTreeSet;

use acloud::blobs::Blob;
use acloud::prelude::*;

use crate::entries::{self, Holds, Item, add, at, holding, room_left, taken};
use crate::tables::{Kept, Project};
use crate::{contents, history, paths};

#[data]
#[derive(PartialEq, Eq)]
pub struct Fresh {
    pub id: Id,
    pub content: Id,
}

pub fn take(project: &Project, folder: &str, blob: Blob) -> Result<Option<Fresh>> {
    let mut room = room_left(project.id)?;
    let name = blob.name.rsplit(['/', '\\']).next().unwrap_or_default();
    let path = paths::clean(&paths::inside(folder, name))?;
    let Some(before) = at(project.id, &path)? else {
        let holds = holding(&path, blob, &mut room)?;
        return add(project, &path, holds).map(|_| None);
    };
    if before.kind == "folder" {
        return Err(taken());
    }
    if before.kind == "text" {
        room += before.size;
    }
    let holds = holding(&path, blob, &mut room)?;
    match holds {
        Holds::Text(body) if before.kind == "text" => Ok(Some(Fresh {
            id: before.id,
            content: contents::add(project.id, &body)?,
        })),
        holds => {
            history::keep(project, history::BEFORE)?;
            instead(project, before, holds).map(|()| None)
        }
    }
}

pub fn beside(project: &Project, folder: &str, blob: Blob) -> Result<String> {
    let name = blob.name.rsplit(['/', '\\']).next().unwrap_or_default();
    let wanted = paths::clean(&paths::inside(folder, name))?;
    history::hold(project.id)?;
    let known = entries::of(project.id)?;
    let known: BTreeSet<String> = known.iter().map(|one| one.path.to_lowercase()).collect();
    let path = paths::free(&wanted, |path| known.contains(&path.to_lowercase()));
    let holds = holding(&path, blob, &mut room_left(project.id)?)?;
    add(project, &path, holds).map(|made| made.path)
}

pub fn instead(project: &Project, before: Item, holds: Holds) -> Result<()> {
    let is_same_kind = matches!((&holds, before.kind.as_str()), (Holds::File(_), "file"));
    if !is_same_kind {
        let path = before.path.clone();
        entries::take_out(&before)?;
        return add(project, &path, holds).map(drop);
    }
    let made = entries::new(project.id, before.path.clone(), holds)?;
    let kept = Kept {
        path: made.path,
        kind: made.kind,
        content: None,
        blob: made.blob,
        linked: made.linked,
        media_type: made.media_type,
        size: made.size,
    };
    entries::becomes(&before, &kept)
}
