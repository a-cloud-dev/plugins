use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::files::{self, Entry, Part, Reading, ReadingState};
use acloud::prelude::*;

use super::gone::{hide, lose, lose_places};
use super::sight::still;
use super::walk::{finish, keep_all};
use super::{FOLDERS, look_again, never};
use crate::parts;

pub const REACH: &str = "*";
const NAME: &str = "PDF";
const KIND: &str = "application/pdf";
const PAGE: u32 = 200;
const CHECKED: i64 = 2_500;

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    Off,
    Unasked,
    Given,
    On,
}

fn is_given(reading: &Reading) -> bool {
    reading.state == ReadingState::Given && reading.kinds.iter().any(|kind| kind == KIND)
}

pub fn agrees() -> Result<bool> {
    Ok(is_given(&files::reading(None)?))
}

pub fn reach(person: &str) -> Result<Reach> {
    let reading = files::reading(None)?;
    if reading.state == ReadingState::SwitchedOff {
        return Ok(Reach::Off);
    }
    if !is_given(&reading) {
        return Ok(Reach::Unasked);
    }
    let is_on = held(person)?.is_some_and(|(_, is_out)| !is_out);
    Ok(if is_on { Reach::On } else { Reach::Given })
}

fn held(person: &str) -> Result<Option<(i64, bool)>> {
    statement(r#"SELECT "id", "is_out" FROM "source" WHERE "person" = $1 AND "folder" = $2"#)
        .bind(person.to_owned())
        .bind(REACH.to_owned())
        .one()
}

pub fn begin() -> Result<()> {
    if !agrees()? {
        return Err(Error::invalid("allow reading all PDFs first"));
    }
    start(&me()?.id)
}

fn start(person: &str) -> Result<()> {
    statement(
        r#"INSERT INTO "source" ("person", "folder", "name", "run", "is_open", "due", "is_out")
           VALUES ($1, $2, $3, 0, false, $4, false)
           ON CONFLICT ("person", "folder") DO UPDATE SET "is_out" = false, "is_open" = false,
               "due" = excluded."due", "walked" = NULL, "since" = NULL"#,
    )
    .bind(person.to_owned())
    .bind(REACH.to_owned())
    .bind(NAME.to_owned())
    .bind(Timestamp::now())
    .execute()?;
    parts::tell(FOLDERS, "")
}

pub fn changed(person: &str) -> Result<()> {
    if held(person)?.is_none() {
        return start(person);
    }
    look_again()
}

fn lose_reached(person: &str) -> Result<()> {
    let places: Vec<(i64,)> =
        statement(r#"SELECT "id" FROM "place" WHERE "person" = $1 AND "folder" = $2"#)
            .bind(person.to_owned())
            .bind(REACH.to_owned())
            .rows()?;
    lose_places(&places.into_iter().map(|(place,)| place).collect::<Vec<_>>())
}

pub fn ended(person: &str) -> Result<()> {
    lose_reached(person)?;
    statement(r#"DELETE FROM "source" WHERE "person" = $1 AND "folder" = $2"#)
        .bind(person.to_owned())
        .bind(REACH.to_owned())
        .execute()?;
    look_again()
}

pub fn walk(source: i64, person: &str, run: i64) -> Result<()> {
    let reading = files::reading(Some(person))?;
    if reading.state == ReadingState::SwitchedOff {
        hide(source)?;
        return super::put_off(source);
    }
    if !is_given(&reading) {
        lose_reached(person)?;
        hide(source)?;
        return super::put_off(source);
    }
    let place = statement(
        r#"INSERT INTO "place" ("source", "person", "folder", "name", "run", "listed", "mixed",
                                "checked", "others")
           VALUES ($1, $2, $3, $4, $5, -1, $6, $7, 0)
           ON CONFLICT ("person", "folder") DO UPDATE SET "run" = excluded."run",
               "mixed" = excluded."mixed"
           RETURNING "id", "listed", "after""#,
    )
    .bind(source)
    .bind(person.to_owned())
    .bind(REACH.to_owned())
    .bind(NAME.to_owned())
    .bind(run)
    .bind(reading.with_shared)
    .bind(never())
    .one::<(i64, i64, Option<String>)>()?;
    let Some((place, listed, after)) = place else {
        return Ok(());
    };
    if listed >= run {
        return finish(source, person, run);
    }
    let part = Part {
        after: after.as_deref(),
        limit: PAGE,
        ..Part::of(KIND)
    };
    let listing = files::mine(Some(person), part)?;
    statement(
        r#"UPDATE "place" SET "after" = $2,
               "listed" = CASE WHEN $2::text IS NULL THEN $3 ELSE "listed" END WHERE "id" = $1"#,
    )
    .bind(place)
    .bind(listing.next)
    .bind(run)
    .execute()?;
    let elsewhere = elsewhere(person, place, &listing.entries)?;
    let mut entries = listing.entries;
    entries.retain(|entry| !elsewhere.contains(&entry.id));
    keep_all(&entries, person, (place, run))
}

fn elsewhere(person: &str, place: i64, entries: &[Entry]) -> Result<BTreeSet<String>> {
    let files: Vec<String> = entries.iter().map(|entry| entry.id.clone()).collect();
    let elsewhere: Vec<(String,)> = statement(
        r#"SELECT w."file" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           JOIN "place" p ON p."id" IN (d."place", -d."place") JOIN "source" s ON s."id" = p."source"
           WHERE d."person" = $1 AND abs(d."place") <> $2 AND NOT s."is_out"
             AND w."file" IN (SELECT jsonb_array_elements_text($3))"#,
    )
    .bind(person.to_owned())
    .bind(place)
    .bind(Json(files))
    .rows()?;
    Ok(elsewhere.into_iter().map(|(file,)| file).collect())
}

pub fn check(place: i64) -> Result<()> {
    let mut after = 0;
    loop {
        let held: Vec<(i64, String)> = statement(
            r#"SELECT d."id", w."file" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
               WHERE d."place" IN ($1, -$1) AND d."id" > $2 ORDER BY d."id" LIMIT $3"#,
        )
        .bind(place)
        .bind(after)
        .bind(CHECKED)
        .rows()?;
        let Some((last, _)) = held.last() else {
            return Ok(());
        };
        after = *last;
        let files: Vec<String> = held.iter().map(|(_, file)| file.clone()).collect();
        let open = still(None, &files)?;
        let lost: Vec<(i64, String)> = held
            .into_iter()
            .filter(|(_, file)| !open.contains(file))
            .collect();
        if !lost.is_empty() {
            lose(&lost)?;
        }
    }
}
