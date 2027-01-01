use std::collections::{BTreeMap, HashSet};
use std::time::Duration;

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;
use acloud::{ErrorKind, Standing, standing_of};

use crate::{ballots, clocks, model, remarks};

const KEPT: Duration = Duration::from_secs(400 * 24 * 60 * 60);
const MOST_AT_ONCE: i64 = 200;
const MOST_READERS: i64 = 4_000;
const FILES_AT_ONCE: usize = 500;

#[derive(Table)]
pub struct Gone {
    pub id: Id,
    #[unique]
    pub file: String,
    #[index]
    pub since: Timestamp,
}

pub fn mark(file: &str) -> Result<()> {
    statement(
        r#"INSERT INTO "gone" ("file", "since") VALUES ($1, $2)
           ON CONFLICT ("file") DO UPDATE SET "since" = excluded."since""#,
    )
    .bind(file.to_owned())
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}

pub fn back(file: &str) -> Result<()> {
    statement(r#"DELETE FROM "gone" WHERE "file" = $1"#)
        .bind(file.to_owned())
        .execute()?;
    Ok(())
}

fn asked(person: Option<&str>, asked: &[String]) -> Result<HashSet<String>> {
    let mut open = HashSet::new();
    for some in asked.chunks(FILES_AT_ONCE) {
        match files::still(person, some) {
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied) => {}
            found => open.extend(found?),
        }
    }
    Ok(open)
}

pub fn still(files: &[String]) -> Result<HashSet<String>> {
    asked(None, files)
}

fn has_anything_open(person: &str) -> Result<bool> {
    let files: Vec<(String,)> = statement(
        r#"SELECT "file" FROM "opened" WHERE "person" = $1 ORDER BY "seen" DESC LIMIT $2"#,
    )
    .bind(person.to_owned())
    .bind(i64::try_from(FILES_AT_ONCE)?)
    .rows()?;
    let files: Vec<String> = files.into_iter().map(|(file,)| file).collect();
    Ok(!asked(Some(person), &files)?.is_empty())
}

fn known_to(files: &[String]) -> Result<Vec<(String, String)>> {
    statement(
        r#"SELECT "person", "file" FROM "opened"
               WHERE "file" IN (SELECT jsonb_array_elements_text($1::jsonb))
           UNION SELECT "author", "file" FROM "remark"
               WHERE "file" IN (SELECT jsonb_array_elements_text($1::jsonb))
           ORDER BY "file" LIMIT $2"#,
    )
    .bind(Json(files.to_vec()))
    .bind(MOST_READERS)
    .rows()
}

struct Asked {
    files: Vec<String>,
    open: HashSet<String>,
    waiting: HashSet<String>,
}

fn who_opens(mut files: Vec<String>) -> Result<Asked> {
    let mut pairs = known_to(&files)?;
    if i64::try_from(pairs.len())? == MOST_READERS {
        let cut = pairs.last().map(|(_, file)| file.clone());
        pairs.retain(|(_, file)| Some(file) != cut.as_ref());
        files.retain(|file| pairs.iter().any(|(_, known)| known == file));
    }
    let mut known_to: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (person, file) in pairs {
        known_to.entry(person).or_default().push(file);
    }
    let people: Vec<&str> = known_to.keys().map(String::as_str).collect();
    let (mut open, mut waiting) = (HashSet::new(), HashSet::new());
    for ((person, files), standing) in known_to.iter().zip(standing_of(&people)?) {
        open.extend(asked(Some(person), files)?);
        if !matches!(standing, Standing::Active | Standing::Gone) && !has_anything_open(person)? {
            waiting.extend(files.iter().cloned());
        }
    }
    Ok(Asked {
        files,
        open,
        waiting,
    })
}

pub fn look_over(last: &str) -> Result<Option<String>> {
    let files: Vec<(String,)> = statement(
        r#"SELECT "file" FROM "opened" WHERE "file" > $1
           UNION SELECT "file" FROM "remark" WHERE "file" > $1
           ORDER BY "file" LIMIT $2"#,
    )
    .bind(last.to_owned())
    .bind(MOST_AT_ONCE)
    .rows()?;
    let files: Vec<String> = files.into_iter().map(|(file,)| file).collect();
    let Some(first) = files.first().cloned() else {
        return Ok(None);
    };
    let seen = who_opens(files)?;
    let (open, shut): (Vec<_>, Vec<_>) = seen
        .files
        .iter()
        .cloned()
        .partition(|file| seen.open.contains(file));
    statement(
        r#"DELETE FROM "gone" WHERE "file" IN (SELECT jsonb_array_elements_text($1::jsonb))"#,
    )
    .bind(Json(open))
    .execute()?;
    statement(
        r#"INSERT INTO "gone" ("file", "since")
           SELECT value, $2 FROM jsonb_array_elements_text($1::jsonb) WHERE true
           ON CONFLICT ("file") DO NOTHING"#,
    )
    .bind(Json(shut))
    .bind(Timestamp::now())
    .execute()?;
    Ok(Some(seen.files.last().cloned().unwrap_or(first)))
}

pub fn forget_old() -> Result<()> {
    let old: Vec<(String,)> =
        statement(r#"SELECT "file" FROM "gone" WHERE "since" < $1 ORDER BY "since" LIMIT $2"#)
            .bind(Timestamp::now().minus(KEPT))
            .bind(MOST_AT_ONCE)
            .rows()?;
    let seen = who_opens(old.into_iter().map(|(file,)| file).collect())?;
    for file in &seen.files {
        if seen.open.contains(file) {
            back(file)?;
        } else if seen.waiting.contains(file) {
            mark(file)?;
        } else {
            forget_unless_there(file)?;
        }
    }
    Ok(())
}

fn forget_unless_there(file: &str) -> Result<()> {
    match files::get(file) {
        Ok(_) => return back(file),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(_) => return Ok(()),
    }
    remarks::file_gone(file)?;
    ballots::file_gone(file)?;
    clocks::file_gone(file)?;
    model::file_gone(file)?;
    back(file)
}
