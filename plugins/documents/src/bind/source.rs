use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::files::{self, Entry};
use acloud::prelude::*;

use super::plan::{MOST_SOURCES, Outcome, Source};
use crate::inbox::open_desk;
use crate::queue::{MOST_BYTES, reason, whole};
use crate::source::{REACH, is_missing, opened, still};

const MOST_TOGETHER: u64 = 34 * 1024 * 1024;

pub struct Held {
    pub id: i64,
    pub file: String,
    pub name: String,
    pub version: String,
    pub place: (i64, i64),
    pub folder: String,
    pub is_locked: bool,
}

type Row = (i64, String, String, String, i64, i64, String, bool);

pub fn held(person: &str, ids: &[i64]) -> Result<Vec<Held>> {
    if ids.is_empty() || ids.len() > MOST_SOURCES {
        return Err(Error::invalid("choose fewer documents"));
    }
    let rows: Vec<Row> = statement(
        r#"SELECT d."id", w."file", w."name", w."version", p."id", p."run", p."folder",
               coalesce(w."reason" = $3, false)
           FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           JOIN "place" p ON p."id" = d."place"
           WHERE d."person" = $1 AND p."person" = $1 AND d."lost" IS NULL
             AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .bind(reason::LOCKED.to_owned())
    .rows()?;
    let files: Vec<String> = rows.iter().map(|row| row.1.clone()).collect();
    let open = still(None, &files)?;
    let rows = rows.into_iter().filter(|row| open.contains(&row.1));
    let mut found: BTreeMap<i64, Held> = rows
        .map(|(id, file, name, version, place, run, folder, is_locked)| {
            let held = Held {
                id,
                file,
                name,
                version,
                place: (place, run),
                folder,
                is_locked,
            };
            (id, held)
        })
        .collect();
    let held = ids.iter().map(|id| found.remove(id));
    held.map(|one| one.ok_or_else(Error::not_found)).collect()
}

pub fn contents(
    held: &[Held],
    asked: &[Source],
) -> Result<std::result::Result<Vec<Vec<u8>>, Outcome>> {
    let mut sum = 0;
    let mut contents = Vec::with_capacity(held.len());
    for (one, asked) in held.iter().zip(asked) {
        let now = opened(&one.file)?;
        if now.version != asked.version {
            return Ok(Err(Outcome::Changed));
        }
        sum += now.size;
        if now.size > MOST_BYTES || sum > MOST_TOGETHER {
            return Ok(Err(Outcome::Large));
        }
        contents.push(whole(&now.blob)?);
    }
    Ok(Ok(contents))
}

pub fn writable(id: &str) -> Result<Option<Entry>> {
    if id == REACH {
        return Ok(None);
    }
    match files::get(id) {
        Ok(entry) => Ok(Some(entry).filter(|entry| entry.writable)),
        Err(error) if is_missing(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn beside(person: &str, held: &Held, chosen: Option<&str>) -> Result<Option<Entry>> {
    if let Some(chosen) = chosen {
        let entry = writable(chosen)?.filter(Entry::is_folder);
        return entry
            .map(Some)
            .ok_or_else(|| Error::invalid("choose a folder that may be changed"));
    }
    match writable(&held.folder)? {
        Some(folder) => Ok(Some(folder)),
        None => open_desk(person),
    }
}
