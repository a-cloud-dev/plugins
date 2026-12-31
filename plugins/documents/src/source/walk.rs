use std::collections::BTreeSet;
use std::time::Duration;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::files::{self, Entry};
use acloud::prelude::*;

use super::gone::{hide, is_gone, look_within_an_hour, lose, lose_source, tidy};
use super::out::is_mixed;
use super::reach::{self, REACH};
use super::{FOLDERS, MOST_DOCUMENTS, PAPERS, SOON, is_read, keep_paper, never};
use crate::inbox::{arrived, is_other};
use crate::parts;

const PAGE: u32 = 200;
const DAY: Duration = Duration::from_secs(24 * 3_600);
const PAUSE: Duration = Duration::from_secs(600);
const LOST_AT_ONCE: i64 = 200;

pub struct Found<'a> {
    pub source: i64,
    pub person: &'a str,
    pub parent: Option<&'a str>,
    pub run: i64,
}

impl Found<'_> {
    pub fn keep(&self, folder: &Entry, name: &str) -> Result<()> {
        statement(
            r#"INSERT INTO "place" ("source", "person", "folder", "parent", "name", "run",
                                    "listed", "mixed", "checked", "others")
               VALUES ($1, $2, $3, $4, $5, $6, -1, true, $7, 0)
               ON CONFLICT ("person", "folder") DO UPDATE SET
                   "source" = excluded."source", "parent" = excluded."parent",
                   "name" = excluded."name", "run" = excluded."run""#,
        )
        .bind(self.source)
        .bind(self.person.to_owned())
        .bind(folder.id.clone())
        .bind(self.parent.map(str::to_owned))
        .bind(name.to_owned())
        .bind(self.run)
        .bind(never())
        .execute()?;
        statement(
            r#"UPDATE "place" SET "mixed" = true, "checked" = $3, "asked" = NULL
               WHERE "folder" = $1 AND "person" <> $2 AND NOT "mixed""#,
        )
        .bind(folder.id.clone())
        .bind(self.person.to_owned())
        .bind(never())
        .execute()?;
        Ok(())
    }

    fn take_over(&self, folder: &str) -> Result<()> {
        let inner = statement(
            r#"SELECT "id" FROM "source" WHERE "person" = $1 AND "folder" = $2 AND "id" <> $3"#,
        )
        .bind(self.person.to_owned())
        .bind(folder.to_owned())
        .bind(self.source)
        .one::<(i64,)>()?;
        let Some((inner,)) = inner else {
            return Ok(());
        };
        statement(r#"UPDATE "place" SET "source" = $2 WHERE "source" = $1"#)
            .bind(inner)
            .bind(self.source)
            .execute()?;
        statement(r#"DELETE FROM "source" WHERE "id" = $1"#)
            .bind(inner)
            .execute()
            .map(|_| ())
    }
}

type Next = (i64, String, Option<String>, String, Option<String>);

pub fn next() -> Result<Option<i64>> {
    let next = statement(
        r#"UPDATE "source" SET "is_open" = true,
               "run" = "run" + CASE WHEN "is_open" THEN 0 ELSE 1 END,
               "due" = CASE WHEN "is_open" THEN "due" ELSE $2 END
           WHERE "id" = (SELECT "id" FROM "source" WHERE NOT "is_out" AND ("is_open" OR "due" <= $1)
                         ORDER BY "is_open" DESC, "due", "id" LIMIT 1 FOR UPDATE SKIP LOCKED)
           RETURNING "id""#,
    )
    .bind(Timestamp::now())
    .bind(Timestamp::now().plus(DAY))
    .one::<(i64,)>()?;
    Ok(next.map(|(id,)| id))
}

pub fn put_off(source: i64) -> Result<()> {
    statement(r#"UPDATE "source" SET "is_open" = false, "due" = $2 WHERE "id" = $1"#)
        .bind(source)
        .bind(Timestamp::now().plus(PAUSE))
        .execute()
        .map(|_| ())
}

fn held(source: i64) -> Result<Option<(String, String, String, i64)>> {
    statement(
        r#"SELECT "person", "folder", "name", "run" FROM "source" WHERE "id" = $1 FOR UPDATE"#,
    )
    .bind(source)
    .one()
}

pub fn walk(source: i64) -> Result<()> {
    let Some((person, folder, name, run)) = held(source)? else {
        return Ok(());
    };
    if folder == REACH {
        return reach::walk(source, &person, run);
    }
    statement(r#"UPDATE "place" SET "run" = $3 WHERE "person" = $1 AND "folder" = $2"#)
        .bind(person.clone())
        .bind(folder.clone())
        .bind(run)
        .execute()?;
    let next: Option<Next> = statement(
        r#"SELECT "id", "folder", "parent", "name", "after" FROM "place"
           WHERE "source" = $1 AND "run" = $2 AND "listed" < $2 ORDER BY "id" LIMIT 1"#,
    )
    .bind(source)
    .bind(run)
    .one()?;
    let Some((place, inner, parent, _, after)) = next else {
        return finish(source, &person, run);
    };
    let listing = match files::children(Some(&inner), after.as_deref(), PAGE) {
        Ok(listing) => listing,
        Err(error) if is_gone(&error) && inner == folder => return root_gone(source),
        Err(error) if is_gone(&error) => {
            return inner_gone(place);
        }
        Err(error) if error.kind() == ErrorKind::Denied && inner != folder => {
            return pass_by(source, place, run);
        }
        Err(error) => return Err(error),
    };
    let mixed = is_mixed(&inner, parent.as_deref(), &person)?;
    statement(
        r#"UPDATE "place" SET "after" = $2, "mixed" = $4,
               "others" = CASE WHEN $4 THEN 0 WHEN "after" IS NULL THEN $5 ELSE "others" + $5 END,
               "listed" = CASE WHEN $2::text IS NULL THEN $3 ELSE "listed" END WHERE "id" = $1"#,
    )
    .bind(place)
    .bind(listing.next)
    .bind(run)
    .bind(mixed)
    .bind(others(&listing.entries))
    .execute()?;
    let shown = shown_name(place, &inner, &folder, &name)?;
    let found = Found {
        source,
        person: &person,
        parent: Some(&inner),
        run,
    };
    for entry in listing.entries.iter().filter(|entry| entry.is_folder()) {
        found.take_over(&entry.id)?;
        found.keep(entry, &format!("{shown} / {}", entry.name))?;
    }
    keep_all(&listing.entries, &person, (place, run))
}

fn inner_gone(place: i64) -> Result<()> {
    statement(r#"UPDATE "place" SET "run" = -1 WHERE "id" = $1"#)
        .bind(place)
        .execute()
        .map(|_| ())
}

fn root_gone(source: i64) -> Result<()> {
    lose_source(source)?;
    hide(source)?;
    statement(r#"UPDATE "source" SET "is_open" = false, "walked" = coalesce("walked", $2) WHERE "id" = $1"#)
        .bind(source)
        .bind(Timestamp::now())
        .execute()?;
    tidy()
}

fn pass_by(source: i64, place: i64, run: i64) -> Result<()> {
    statement(
        r#"WITH "passed" AS (
               UPDATE "place" SET "run" = $3, "listed" = $3, "after" = NULL, "mixed" = true,
                   "asked" = NULL FROM "place" b
               WHERE b."id" = $2 AND "place"."source" = $1
                 AND ("place"."id" = b."id"
                      OR starts_with("place"."name", concat(b."name", ' / ')))
               RETURNING "place"."id")
           UPDATE "document" SET "run" = $3 FROM "passed"
           WHERE "document"."place" IN ("passed"."id", -"passed"."id")"#,
    )
    .bind(source)
    .bind(place)
    .bind(run)
    .execute()?;
    look_within_an_hour(source)
}

fn shown_name(place: i64, inner: &str, root: &str, name: &str) -> Result<String> {
    if inner == root {
        let shown = files::get(root).map_or_else(|_| name.to_owned(), |entry| entry.name);
        statement(
            r#"WITH "named" AS (UPDATE "place" SET "name" = $2 WHERE "id" = $1 RETURNING "source")
               UPDATE "source" SET "name" = $2 WHERE "id" IN (SELECT "source" FROM "named")"#,
        )
        .bind(place)
        .bind(shown.clone())
        .execute()?;
        return Ok(shown);
    }
    let held = statement(r#"SELECT "name" FROM "place" WHERE "id" = $1"#)
        .bind(place)
        .one::<(String,)>()?;
    Ok(held.map(|(name,)| name).unwrap_or_default())
}

pub fn others(entries: &[Entry]) -> i64 {
    let others = entries
        .iter()
        .filter(|entry| is_other(entry) && !is_read(entry));
    i64::try_from(others.count()).unwrap_or(i64::MAX)
}

pub fn soon() -> Result<bool> {
    let soon =
        statement(r#"SELECT EXISTS (SELECT 1 FROM "source" WHERE "due" < $1 AND NOT "is_out")"#)
            .bind(Timestamp::now().plus(SOON).plus(SOON))
            .one::<(bool,)>()?;
    Ok(soon.is_some_and(|(is_soon,)| is_soon))
}

fn known(entries: &[&Entry], person: &str) -> Result<BTreeSet<String>> {
    let files: Vec<String> = entries.iter().map(|entry| entry.id.clone()).collect();
    let known: Vec<(String,)> = statement(
        r#"SELECT w."file" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           WHERE d."person" = $1 AND w."file" IN (SELECT jsonb_array_elements_text($2))"#,
    )
    .bind(person.to_owned())
    .bind(Json(files))
    .rows()?;
    Ok(known.into_iter().map(|(file,)| file).collect())
}

fn room(person: &str) -> Result<i64> {
    let held =
        statement(r#"SELECT count(*) FROM "document" WHERE "person" = $1 AND "lost" IS NULL"#)
            .bind(person.to_owned())
            .one::<(i64,)>()?;
    Ok(MOST_DOCUMENTS - held.map_or(0, |(count,)| count))
}

pub fn is_full(person: &str) -> Result<bool> {
    Ok(room(person)? <= 0)
}

pub fn keep_all(entries: &[Entry], person: &str, (place, run): (i64, i64)) -> Result<()> {
    let entries: Vec<&Entry> = entries.iter().filter(|entry| is_read(entry)).collect();
    let known = known(&entries, person)?;
    let mut room = room(person)?;
    let mut new = Vec::new();
    for entry in entries {
        if !known.contains(&entry.id) {
            if room <= 0 {
                continue;
            }
            room -= 1;
        }
        let Some(paper) = keep_paper(entry, person)? else {
            continue;
        };
        let added = statement(
            r#"INSERT INTO "document" ("person", "paper", "place", "run", "added", "is_stale")
               VALUES ($1, $2, $3, $4, $5, true)
               ON CONFLICT ("person", "paper") DO UPDATE SET "place" =
                       CASE WHEN "document"."away" IS NULL THEN excluded."place" ELSE -excluded."place" END,
                   "is_stale" = "document"."is_stale" OR abs("document"."place") <> excluded."place",
                   "run" = excluded."run", "lost" = NULL
               RETURNING "id", "added" = $5"#,
        )
        .bind(person.to_owned())
        .bind(paper)
        .bind(place)
        .bind(run)
        .bind(Timestamp::now())
        .one::<(i64, bool)>()?;
        new.extend(added.filter(|(_, is_new)| *is_new).map(|(id, _)| id));
    }
    arrived(person, place, &new)?;
    parts::tell(crate::order::ORDER, "")?;
    parts::tell(PAPERS, "")
}

pub fn finish(source: i64, person: &str, run: i64) -> Result<()> {
    let lost = statement(
        r#"SELECT d."id", w."file" FROM "document" d
           JOIN "place" p ON p."id" IN (d."place", -d."place") JOIN "paper" w ON w."id" = d."paper"
           WHERE p."source" = $1 AND d."person" = $2
             AND (p."run" < $3 OR d."run" < $3) LIMIT $4"#,
    )
    .bind(source)
    .bind(person.to_owned())
    .bind(run)
    .bind(LOST_AT_ONCE)
    .rows::<(i64, String)>()?;
    if !lost.is_empty() {
        return lose(&lost);
    }
    statement(r#"DELETE FROM "place" WHERE "source" = $1 AND "run" < $2"#)
        .bind(source)
        .bind(run)
        .execute()?;
    statement(
        r#"UPDATE "source" SET "is_open" = false, "walked" = $2,
               "since" = coalesce("since", $2) WHERE "id" = $1"#,
    )
    .bind(source)
    .bind(Timestamp::now())
    .execute()?;
    tidy()?;
    parts::tell(FOLDERS, "")
}
