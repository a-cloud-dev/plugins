use acloud::ErrorKind;
use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::files::{self, Entry};
use acloud::prelude::*;

use super::export::{self, Kind};
use super::{Only, asked, held};
use crate::language::refuse;
use crate::tables::{Copied, Follower, Form, NewCopied, NewFollower};

const NAMES_TRIED: u32 = 50;
const FILES_AT_ONCE: i64 = 10;

#[data]
pub struct Place {
    pub folder: String,
    pub kind: Kind,
    #[serde(flatten)]
    pub only: Only,
}

#[data]
pub struct Wish {
    pub folder: String,
    pub files: bool,
}

#[data]
pub struct Kept {
    pub node: String,
    pub name: String,
    pub more: bool,
}

#[data]
pub struct Linked {
    pub node: String,
    pub name: String,
    pub stale: bool,
}

pub fn follower(form: Id) -> Result<Follower> {
    let person = me()?.id;
    let found = Follower::query()
        .filter(Follower::FORM.eq(form))
        .filter(Follower::PERSON.eq(person.clone()))
        .first()?;
    if let Some(found) = found {
        return Ok(found);
    }
    Follower::insert(NewFollower {
        form,
        person,
        tell: String::new(),
        told: 0,
        folder: None,
        file: None,
        files: false,
        news: 0,
        rev: 0,
    })
}

fn known(form: Id) -> Result<Option<Follower>> {
    Follower::query()
        .filter(Follower::FORM.eq(form))
        .filter(Follower::PERSON.eq(me()?.id))
        .first()
}

fn no_folder(error: Error) -> Error {
    match error.kind() {
        ErrorKind::NotFound | ErrorKind::Denied => refuse(
            "Nothing can be saved in this folder. Choose another one.",
            "In diesem Ordner lässt sich nichts speichern. Wähle einen anderen.",
        ),
        _ => error,
    }
}

fn numbered(name: &str, number: u32) -> String {
    match name.rsplit_once('.') {
        Some((stem, end)) if !stem.is_empty() => format!("{stem} ({number}).{end}"),
        _ => format!("{name} ({number})"),
    }
}

fn put(folder: &str, name: &str, content: &Blob) -> Result<Entry> {
    let mut free = name.to_owned();
    for number in 2..=NAMES_TRIED {
        match files::create(folder, &free, content) {
            Err(error) if error.kind() == ErrorKind::Conflict => free = numbered(name, number),
            made => return made.map_err(no_folder),
        }
    }
    files::create(folder, &free, content).map_err(no_folder)
}

fn told(entry: Entry, more: bool) -> Kept {
    Kept {
        node: entry.id,
        name: entry.name,
        more,
    }
}

pub fn save(id: Id, place: &Place) -> Result<Kept> {
    let form = held(id)?.form;
    let made = export::made(&form, &asked(&form), place.kind, &place.only)?;
    Ok(told(put(&place.folder, &made.name, &made)?, false))
}

pub fn linked(form: &Form) -> Result<Option<Linked>> {
    let Some((held, node)) = known(form.id)?.and_then(|held| {
        let node = held.file.clone()?;
        Some((held, node))
    }) else {
        return Ok(None);
    };
    match files::get(&node) {
        Ok(entry) => Ok(Some(Linked {
            stale: held.news != form.news || held.rev != form.rev,
            name: entry.name,
            node,
        })),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied) => Ok(None),
        Err(error) => Err(error),
    }
}

type Waiting = Vec<(Id, String, String)>;

fn waiting(form: Id, follower: Id) -> Result<Waiting> {
    statement(
        r#"SELECT "f"."id", "f"."name", "f"."blob" FROM "answer_file" AS "f"
           JOIN "answer" AS "a" ON "a"."id" = "f"."answer"
           WHERE "a"."form" = $1 AND NOT EXISTS (
             SELECT 1 FROM "copied" AS "c" WHERE "c"."file" = "f"."id" AND "c"."follower" = $2)
           ORDER BY "a"."code", "f"."name" LIMIT $3"#,
    )
    .bind(form)
    .bind(follower)
    .bind(FILES_AT_ONCE + 1)
    .rows()
}

fn copy_files(folder: &str, waiting: &Waiting) -> Result<Vec<Id>> {
    let mut copied = Vec::new();
    for (id, name, blob) in waiting.iter().take(FILES_AT_ONCE as usize) {
        put(folder, name, &blobs::get(blob)?)?;
        copied.push(*id);
    }
    Ok(copied)
}

fn write(form: &Form, before: Option<&Follower>, wanted: Wish) -> Result<Kept> {
    let made = export::made(form, &asked(form), Kind::Xlsx, &Only::default())?;
    let entry = match before.and_then(|held| held.file.as_deref()) {
        Some(node) => files::get(node)?.replace(&made)?,
        None => put(&wanted.folder, &made.name, &made)?,
    };
    let none = Id::from(0);
    let waiting = if wanted.files {
        waiting(form.id, before.map_or(none, |held| held.id))?
    } else {
        Vec::new()
    };
    let copied = copy_files(&wanted.folder, &waiting)?;
    let kept = follower(form.id)?;
    let follower = kept.id;
    Follower {
        folder: Some(wanted.folder),
        file: Some(entry.id.clone()),
        files: wanted.files,
        news: form.news,
        rev: form.rev,
        ..kept
    }
    .update()?;
    for file in &copied {
        Copied::insert(NewCopied {
            follower,
            file: *file,
        })?;
    }
    acloud::live::changed(Subject::new("results", form.id))?;
    Ok(told(entry, waiting.len() > copied.len()))
}

pub fn connect(id: Id, wanted: Wish) -> Result<Kept> {
    let form = held(id)?.form;
    let before = known(id)?.map(|held| Follower { file: None, ..held });
    write(&form, before.as_ref(), wanted)
}

pub fn refresh(id: Id) -> Result<Option<Kept>> {
    let form = held(id)?.form;
    let Some(before) = known(id)? else {
        return Ok(None);
    };
    let (Some(folder), Some(_)) = (before.folder.clone(), before.file.as_ref()) else {
        return Ok(None);
    };
    let files = before.files;
    match write(&form, Some(&before), Wish { folder, files }) {
        Err(error) if error.kind() == ErrorKind::Conflict => Ok(None),
        kept => kept.map(Some),
    }
}

pub fn leave(id: Id) -> Result<()> {
    held(id)?;
    if let Some(held) = known(id)? {
        Follower {
            file: None,
            folder: None,
            ..held
        }
        .update()?;
    }
    Ok(())
}
