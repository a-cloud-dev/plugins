use std::collections::BTreeSet;

use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;

use crate::language::refuse;
use crate::paths;
use crate::tables::{Entry, NewEntry, Project};

pub const MOST_ENTRIES: usize = 4000;
pub const MOST_TEXT: usize = 1024 * 1024;
pub const MOST_TEXTS: i64 = 6 * 1024 * 1024;
const MOST_FILE: u64 = 64 * 1024 * 1024;

#[data]
pub struct Shown {
    pub id: Id,
    pub path: String,
    pub kind: String,
    pub size: i64,
    pub blob: Option<String>,
}

pub enum Holds {
    Text(String),
    File(Blob),
    Folder,
}

pub fn of(project: Id) -> Result<Vec<Entry>> {
    Entry::query()
        .filter(Entry::PROJECT.eq(project))
        .order_by(Entry::PATH)
        .all()
}

pub fn list(project: Id) -> Result<Vec<Shown>> {
    let rows: Vec<(Id, String, String, i64, Option<String>)> =
        statement("SELECT id, path, kind, size, blob FROM entry WHERE project = $1 ORDER BY path")
            .bind(project)
            .rows()?;
    let shown = rows.into_iter().map(|(id, path, kind, size, blob)| Shown {
        id,
        path,
        kind,
        size,
        blob,
    });
    Ok(shown.collect())
}

pub fn at(project: Id, path: &str) -> Result<Option<Entry>> {
    Entry::query()
        .filter(Entry::PROJECT.eq(project))
        .filter(Entry::PATH.eq(path))
        .first()
}

pub fn get(project: Id, id: Id) -> Result<Entry> {
    let found = Entry::query().filter(Entry::ID.eq(id)).first()?;
    found
        .filter(|entry| entry.project == project)
        .ok_or_else(Error::not_found)
}

fn new(project: Id, path: String, holds: Holds) -> Result<NewEntry> {
    let now = Timestamp::now();
    let plain = NewEntry {
        project,
        path,
        kind: "folder".to_owned(),
        body: String::new(),
        blob: None,
        media_type: String::new(),
        size: 0,
        changed_at: now,
    };
    Ok(match holds {
        Holds::Folder => plain,
        Holds::Text(body) => NewEntry {
            kind: "text".to_owned(),
            size: i64::try_from(body.len())?,
            media_type: "text/plain".to_owned(),
            body,
            ..plain
        },
        Holds::File(blob) => {
            blob.keep()?;
            NewEntry {
                kind: "file".to_owned(),
                size: i64::try_from(blob.size)?,
                media_type: blob.media_type,
                blob: Some(blob.id),
                ..plain
            }
        }
    })
}

pub fn put_all(project: Id, wanted: Vec<(String, Holds)>) -> Result<()> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut rows = Vec::new();
    for (path, holds) in wanted {
        for folder in paths::folders(&path) {
            if seen.insert(folder.clone()) {
                rows.push(new(project, folder, Holds::Folder)?);
            }
        }
        if seen.insert(path.clone()) {
            rows.push(new(project, path, holds)?);
        }
    }
    if rows.len() > MOST_ENTRIES {
        return Err(too_many());
    }
    while !rows.is_empty() {
        let rest = rows.split_off(rows.len().min(200));
        Entry::insert_all(std::mem::replace(&mut rows, rest))?;
    }
    Ok(())
}

fn too_many() -> Error {
    refuse(
        "A project holds at most 4,000 files",
        "Ein Projekt fasst höchstens 4.000 Dateien",
    )
}

fn above(project: Id, path: &str) -> Result<()> {
    for folder in paths::folders(path) {
        match at(project, &folder)? {
            Some(found) if found.kind == "folder" => {}
            Some(_) => return Err(taken()),
            None => {
                Entry::insert(new(project, folder, Holds::Folder)?)?;
            }
        }
    }
    Ok(())
}

fn taken() -> Error {
    refuse(
        "There is already something with this name",
        "Diesen Namen gibt es hier schon",
    )
}

pub fn add(project: &Project, path: &str, holds: Holds) -> Result<Entry> {
    let path = paths::clean(path)?;
    if at(project.id, &path)?.is_some() {
        return Err(taken());
    }
    if of_count(project.id)? >= MOST_ENTRIES {
        return Err(too_many());
    }
    above(project.id, &path)?;
    Entry::insert(new(project.id, path, holds)?)
}

fn of_count(project: Id) -> Result<usize> {
    let count: Option<(i64,)> = statement("SELECT count(*) FROM entry WHERE project = $1")
        .bind(project)
        .one()?;
    Ok(usize::try_from(count.map_or(0, |(count,)| count))?)
}

pub fn fits(blob: &Blob) -> Result<()> {
    if blob.size <= MOST_FILE {
        return Ok(());
    }
    Err(refuse(
        "A file can have at most 64 MB",
        "Eine Datei darf höchstens 64 MB haben",
    ))
}

pub fn holding(name: &str, blob: Blob, room: &mut i64) -> Result<Holds> {
    fits(&blob)?;
    let size = i64::try_from(blob.size)?;
    let is_small = blob.size <= MOST_TEXT as u64 && size <= *room;
    if is_small
        && paths::may_be_text(name)
        && let Some(text) = readable(&blob.bytes()?)
    {
        *room -= i64::try_from(text.len())?;
        return Ok(Holds::Text(text));
    }
    Ok(Holds::File(blob))
}

pub fn readable(bytes: &[u8]) -> Option<String> {
    if bytes.contains(&0) {
        return None;
    }
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned(),
    };
    Some(text.replace("\r\n", "\n").replace('\r', "\n"))
}

pub fn room_left(project: Id) -> Result<i64> {
    let held: Option<(i64,)> = statement(
        "SELECT coalesce(sum(size), 0)::bigint FROM entry WHERE project = $1 AND kind = 'text'",
    )
    .bind(project)
    .one()?;
    Ok(MOST_TEXTS - held.map_or(0, |(held,)| held))
}

pub fn upload(project: &Project, folder: &str, blob: Blob) -> Result<Entry> {
    let mut room = room_left(project.id)?;
    let name = blob.name.rsplit(['/', '\\']).next().unwrap_or_default();
    let path = match folder {
        "" => name.to_owned(),
        folder => format!("{folder}/{name}"),
    };
    let path = paths::clean(&path)?;
    let Some(before) = at(project.id, &path)? else {
        let holds = holding(&path, blob, &mut room)?;
        return add(project, &path, holds);
    };
    if before.kind == "folder" {
        return Err(taken());
    }
    let holds = holding(&path, blob, &mut room)?;
    let made = new(project.id, path, holds)?;
    let changed = Entry {
        kind: made.kind,
        body: made.body,
        blob: made.blob,
        media_type: made.media_type,
        size: made.size,
        changed_at: made.changed_at,
        ..before
    };
    changed.update()
}

pub fn rename(project: &Project, id: Id, to: &str) -> Result<()> {
    let entry = get(project.id, id)?;
    let to = paths::clean(to)?;
    if to == entry.path {
        return Ok(());
    }
    if at(project.id, &to)?.is_some() || to.starts_with(&format!("{}/", entry.path)) {
        return Err(taken());
    }
    above(project.id, &to)?;
    statement(
        "UPDATE entry SET path = $3 || substr(path, length($2) + 1), changed_at = $4
         WHERE project = $1 AND (path = $2 OR starts_with(path, $2 || '/'))",
    )
    .bind(project.id)
    .bind(entry.path.clone())
    .bind(to.clone())
    .bind(Timestamp::now())
    .execute()?;
    follow(project, &entry.path, &to)
}

fn follow(project: &Project, from: &str, to: &str) -> Result<()> {
    let rest = project.main.strip_prefix(from);
    let Some(rest) = rest.filter(|rest| rest.is_empty() || rest.starts_with('/')) else {
        return Ok(());
    };
    statement("UPDATE project SET main = $2 WHERE id = $1")
        .bind(project.id)
        .bind(format!("{to}{rest}"))
        .execute()?;
    Ok(())
}

pub fn remove(project: &Project, id: Id) -> Result<()> {
    let entry = get(project.id, id)?;
    statement(
        "DELETE FROM entry WHERE project = $1 AND (path = $2 OR starts_with(path, $2 || '/'))",
    )
    .bind(project.id)
    .bind(entry.path)
    .execute()?;
    Ok(())
}

pub fn blob_of(entry: &Entry) -> Result<Option<Blob>> {
    entry.blob.as_deref().map(blobs::get).transpose()
}
