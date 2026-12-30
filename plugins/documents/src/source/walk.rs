use std::time::Duration;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::files::{self, Entry};
use acloud::prelude::*;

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
            r#"UPDATE "place" SET "mixed" = true, "checked" = $3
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
           WHERE "id" = (SELECT "id" FROM "source" WHERE "is_open" OR "due" <= $1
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

pub fn walk(source: i64) -> Result<()> {
    let held = statement(
        r#"SELECT "person", "folder", "name", "run" FROM "source" WHERE "id" = $1 FOR UPDATE"#,
    )
    .bind(source)
    .one::<(String, String, String, i64)>()?;
    let Some((person, folder, name, run)) = held else {
        return Ok(());
    };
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
        Err(error) if is_missing(&error) && inner == folder => {
            return super::drop_source(source, &person);
        }
        Err(error) if is_missing(&error) => {
            return statement(r#"UPDATE "place" SET "run" = -1 WHERE "id" = $1"#)
                .bind(place)
                .execute()
                .map(|_| ());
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

pub fn is_missing(error: &Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied)
}

fn is_mixed(folder: &str, parent: Option<&str>, person: &str) -> Result<bool> {
    let granted = files::granted()?;
    let granted: Vec<[String; 2]> = granted
        .into_iter()
        .map(|grant| [grant.folder.id, grant.person])
        .collect();
    let mixed = statement(
        r#"SELECT EXISTS (SELECT 1 FROM "place" WHERE "folder" = $1 AND "person" <> $3)
               OR EXISTS (SELECT 1 FROM "place" WHERE "folder" = $2 AND "person" = $3 AND "mixed")
               OR EXISTS (SELECT 1 FROM "source" WHERE "person" <> $3 AND "walked" IS NULL)
               OR EXISTS (SELECT 1 FROM jsonb_array_elements($4) AS g(pair)
                          WHERE NOT EXISTS (SELECT 1 FROM "place" p
                              WHERE p."folder" = g.pair->>0 AND p."person" = g.pair->>1))"#,
    )
    .bind(folder.to_owned())
    .bind(parent.unwrap_or_default().to_owned())
    .bind(person.to_owned())
    .bind(Json(granted))
    .one::<(bool,)>()?;
    Ok(mixed.is_none_or(|(mixed,)| mixed))
}

pub fn others(entries: &[Entry]) -> i64 {
    let others = entries
        .iter()
        .filter(|entry| is_other(entry) && !is_read(entry));
    i64::try_from(others.count()).unwrap_or(i64::MAX)
}

pub fn soon() -> Result<bool> {
    let soon = statement(r#"SELECT EXISTS (SELECT 1 FROM "source" WHERE "due" < $1)"#)
        .bind(Timestamp::now().plus(SOON).plus(SOON))
        .one::<(bool,)>()?;
    Ok(soon.is_some_and(|(is_soon,)| is_soon))
}

pub fn keep_all(entries: &[Entry], person: &str, (place, run): (i64, i64)) -> Result<()> {
    let held = statement(r#"SELECT count(*) FROM "document" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .one::<(i64,)>()?;
    let held = held.map_or(0, |(count,)| count);
    let mut new = Vec::new();
    for entry in entries.iter().filter(|entry| is_read(entry)) {
        if held + new.len() as i64 >= MOST_DOCUMENTS {
            break;
        }
        let Some(paper) = keep_paper(entry, person)? else {
            continue;
        };
        let added = statement(
            r#"INSERT INTO "document" ("person", "paper", "place", "run", "added", "is_stale")
               VALUES ($1, $2, $3, $4, $5, true)
               ON CONFLICT ("person", "paper") DO UPDATE SET "place" = excluded."place",
                   "is_stale" = "document"."is_stale" OR "document"."place" <> excluded."place",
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

fn finish(source: i64, person: &str, run: i64) -> Result<()> {
    let lost = statement(
        r#"SELECT d."id", w."file" FROM "document" d
           JOIN "place" p ON p."id" = d."place" JOIN "paper" w ON w."id" = d."paper"
           WHERE p."source" = $1 AND d."person" = $2
             AND (p."run" < $3 OR (d."run" < $3 AND NOT p."mixed")) LIMIT $4"#,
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
    statement(r#"DELETE FROM "document" WHERE "person" = $1 AND "place" = 0 AND "lost" < $2"#)
        .bind(person.to_owned())
        .bind(Timestamp::now().minus(DAY))
        .execute()?;
    statement(
        r#"UPDATE "source" SET "is_open" = false, "walked" = $2,
               "since" = coalesce("since", $2) WHERE "id" = $1"#,
    )
    .bind(source)
    .bind(Timestamp::now())
    .execute()?;
    super::drop_unheld()?;
    parts::tell(FOLDERS, "")
}

pub fn lose(documents: &[(i64, String)]) -> Result<()> {
    let mut is_elsewhere = false;
    for (document, file) in documents {
        match files::get(file) {
            Ok(_) => {
                is_elsewhere = true;
                statement(r#"UPDATE "document" SET "place" = 0, "lost" = $2 WHERE "id" = $1"#)
                    .bind(*document)
                    .bind(Timestamp::now())
                    .execute()?;
            }
            Err(error) if is_missing(&error) => {
                statement(r#"DELETE FROM "document" WHERE "id" = $1"#)
                    .bind(*document)
                    .execute()?;
            }
            Err(error) => return Err(error),
        }
    }
    if is_elsewhere {
        super::look_again()?;
    }
    super::drop_unheld()
}
