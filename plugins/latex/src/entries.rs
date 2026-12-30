use std::collections::BTreeSet;

use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;

use crate::language::refuse;
use crate::long::{self, Place};
use crate::tables::{Entry, Kept, NewEntry, Project};
use crate::{history, links, paths, remarks, tidying};

const MOST_ROWS: usize = 200;
const MOST_WRITTEN: usize = 400_000;
pub const MOST_ENTRIES: usize = 2000;
pub const MOST_TEXT_FILES: usize = 800;
const MOST_NAMES: usize = 200_000;
pub const MOST_TEXT: usize = 2 * 1024 * 1024;
pub const MOST_TEXTS: i64 = 6 * 1024 * 1024;
const MOST_FILE: u64 = 64 * 1024 * 1024;

#[data]
pub struct Shown {
    pub id: Id,
    pub path: String,
    pub kind: String,
    pub size: i64,
    pub blob: Option<String>,
    pub linked: Option<String>,
    pub called: Option<String>,
}

pub enum Holds {
    Text(String),
    File(Blob),
    Link { file: String, media_type: String },
    Folder,
}

pub struct Item {
    pub id: Id,
    pub project: Id,
    pub path: String,
    pub kind: String,
    pub blob: Option<String>,
    pub linked: Option<String>,
    pub media_type: String,
    pub size: i64,
}

type Row = (
    Id,
    String,
    String,
    Option<String>,
    Option<String>,
    String,
    i64,
);

impl Item {
    fn from(project: Id, (id, path, kind, blob, linked, media_type, size): Row) -> Self {
        Self {
            id,
            project,
            path,
            kind,
            blob,
            linked,
            media_type,
            size,
        }
    }

    pub fn body(&self) -> Result<String> {
        long::read(Place::Entry, self.id)
    }
}

pub fn of(project: Id) -> Result<Vec<Item>> {
    let rows: Vec<Row> = statement(
        "SELECT id, path, kind, blob, linked, media_type, size FROM entry WHERE project = $1
         ORDER BY lower(path) COLLATE \"C\", path COLLATE \"C\"",
    )
    .bind(project)
    .rows()?;
    let item = |row| Item::from(project, row);
    Ok(rows.into_iter().map(item).collect())
}

pub fn list(project: Id) -> Result<Vec<Shown>> {
    let shown = |item: Item| Shown {
        id: item.id,
        path: item.path,
        kind: item.kind,
        size: item.size,
        blob: item.blob,
        linked: item.linked,
        called: None,
    };
    Ok(of(project)?.into_iter().map(shown).collect())
}

pub fn at(project: Id, path: &str) -> Result<Option<Item>> {
    let row: Option<Row> = statement(
        "SELECT id, path, kind, blob, linked, media_type, size FROM entry WHERE project = $1 AND path = $2",
    )
    .bind(project)
    .bind(path.to_owned())
    .one()?;
    Ok(row.map(|row| Item::from(project, row)))
}

pub fn part(project: Id, entry: Id, number: i32) -> Result<long::Part> {
    let entry = get(project, entry)?;
    match entry.kind == "text" {
        true => long::part(long::Place::Entry, entry.id, number),
        false => Err(Error::not_found()),
    }
}

pub fn get(project: Id, id: Id) -> Result<Item> {
    let row: Option<Row> = statement(
        "SELECT id, path, kind, blob, linked, media_type, size FROM entry WHERE project = $1 AND id = $2",
    )
    .bind(project)
    .bind(id)
    .one()?;
    row.map(|row| Item::from(project, row))
        .ok_or_else(Error::not_found)
}

pub fn new(project: Id, path: String, holds: Holds) -> Result<NewEntry> {
    let now = Timestamp::now();
    let plain = NewEntry {
        project,
        path,
        kind: "folder".to_owned(),
        body: String::new(),
        blob: None,
        linked: None,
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
        Holds::Link { file, media_type } => NewEntry {
            kind: links::KIND.to_owned(),
            linked: Some(file),
            media_type,
            ..plain
        },
        Holds::File(blob) => {
            tidying::keep(&blob)?;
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
    let mut seen: BTreeSet<String> = of(project)?.into_iter().map(|item| item.path).collect();
    let mut rows = Vec::new();
    let mut long = Vec::new();
    for (path, holds) in wanted {
        for folder in paths::folders(&path) {
            if seen.insert(folder.clone()) {
                rows.push(new(project, folder, Holds::Folder)?);
            }
        }
        if seen.insert(path.clone()) {
            let mut row = new(project, path, holds)?;
            let rest = long::split(&mut row.body);
            if !rest.is_empty() {
                long.push((row.path.clone(), rest));
            }
            rows.push(row);
        }
    }
    let names: usize = rows.iter().map(|row| row.path.len()).sum();
    let texts = rows.iter().filter(|row| row.kind == "text").count();
    may_hold(rows.len(), texts, names)?;
    while !rows.is_empty() {
        let rest = rows.split_off(at_once(&rows));
        Entry::insert_all(std::mem::replace(&mut rows, rest))?;
    }
    for (path, rest) in long {
        let item = at(project, &path)?.ok_or_else(Error::not_found)?;
        long::append(Place::Entry, item.id, &rest)?;
    }
    still_fits(project)
}

fn at_once(rows: &[NewEntry]) -> usize {
    let mut size = 0;
    let fits = rows.iter().take(MOST_ROWS).take_while(|row| {
        size += row.body.len();
        size <= MOST_WRITTEN
    });
    fits.count().max(1)
}

fn may_hold(files: usize, texts: usize, names: usize) -> Result<()> {
    if files > MOST_ENTRIES || names > MOST_NAMES || texts > MOST_TEXT_FILES {
        return Err(refuse(
            "A project holds at most 2,000 files, 800 of them texts",
            "Ein Projekt fasst höchstens 2.000 Dateien, davon 800 Texte",
        ));
    }
    Ok(())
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

pub fn taken() -> Error {
    refuse(
        "There is already something with this name",
        "Diesen Namen gibt es hier schon",
    )
}

pub fn add(project: &Project, path: &str, holds: Holds) -> Result<Item> {
    let path = paths::clean(path)?;
    if at(project.id, &path)?.is_some() {
        return Err(taken());
    }
    above(project.id, &path)?;
    let mut row = new(project.id, path, holds)?;
    let rest = long::split(&mut row.body);
    let made = Entry::insert(row)?;
    long::append(Place::Entry, made.id, &rest)?;
    still_fits(project.id)?;
    get(project.id, made.id)
}

fn still_fits(project: Id) -> Result<()> {
    let held: Option<(i64, i64, i64)> = statement(
        "SELECT count(*), count(*) FILTER (WHERE kind = 'text'), coalesce(sum(octet_length(path)), 0)::bigint FROM entry WHERE project = $1",
    )
    .bind(project)
    .one()?;
    let (count, texts, names) = held.unwrap_or_default();
    may_hold(count.try_into()?, texts.try_into()?, names.try_into()?)
}

pub fn fits(size: u64) -> Result<()> {
    if size <= MOST_FILE {
        return Ok(());
    }
    Err(refuse(
        "A file can have at most 64 MB",
        "Eine Datei darf höchstens 64 MB haben",
    ))
}

pub fn holding(name: &str, blob: Blob, room: &mut i64) -> Result<Holds> {
    fits(blob.size)?;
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
    if !bytes.contains(&b'\r') {
        return Some(text);
    }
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
    still_fits(project.id)?;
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
    history::keep(project, history::BEFORE)?;
    remarks::park(project.id, &entry.path)?;
    statement(
        "DELETE FROM entry WHERE project = $1 AND (path = $2 OR starts_with(path, $2 || '/'))",
    )
    .bind(project.id)
    .bind(entry.path)
    .execute()?;
    Ok(())
}

pub fn take_out(entry: &Item) -> Result<()> {
    remarks::park(entry.project, &entry.path)?;
    Entry::delete(entry.id)
}

pub fn becomes(entry: &Item, kept: &Kept) -> Result<()> {
    statement(
        "UPDATE entry SET kind = $2, blob = $3, media_type = $4, size = $5, changed_at = $6, linked = $7, body = ''
         WHERE id = $1",
    )
    .bind(entry.id)
    .bind(kept.kind.clone())
    .bind(kept.blob.clone())
    .bind(kept.media_type.clone())
    .bind(kept.size)
    .bind(Timestamp::now())
    .bind(kept.linked.clone())
    .execute()?;
    Ok(())
}

pub fn blob_of(entry: &Item) -> Result<Option<Blob>> {
    entry.blob.as_deref().map(blobs::get).transpose()
}
