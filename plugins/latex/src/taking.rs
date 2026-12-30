use acloud::blobs::Blob;
use acloud::prelude::*;

use crate::entries::{self, Holds, add, at, holding, room_left, taken};
use crate::tables::{Entry, Project};
use crate::{history, paths};

#[data]
#[derive(PartialEq, Eq)]
pub struct Fresh {
    pub id: Id,
    pub body: String,
}

pub fn take(project: &Project, folder: &str, blob: Blob) -> Result<Option<Fresh>> {
    let mut room = room_left(project.id)?;
    let name = blob.name.rsplit(['/', '\\']).next().unwrap_or_default();
    let path = match folder {
        "" => name.to_owned(),
        folder => format!("{folder}/{name}"),
    };
    let path = paths::clean(&path)?;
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
            body,
        })),
        holds => {
            history::keep(project, "")?;
            instead(project, before, holds).map(|()| None)
        }
    }
}

fn instead(project: &Project, before: Entry, holds: Holds) -> Result<()> {
    let is_same_kind = matches!((&holds, before.kind.as_str()), (Holds::File(_), "file"));
    if !is_same_kind {
        let path = before.path.clone();
        entries::take_out(&before)?;
        return add(project, &path, holds).map(drop);
    }
    let made = entries::new(project.id, before.path.clone(), holds)?;
    let changed = Entry {
        blob: made.blob,
        media_type: made.media_type,
        size: made.size,
        changed_at: made.changed_at,
        ..before
    };
    changed.update().map(drop)
}
