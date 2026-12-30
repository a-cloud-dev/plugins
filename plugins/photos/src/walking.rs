use std::time::Duration;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::files::{self, Entry};
use acloud::prelude::*;

use crate::fold::fold;
use crate::tables::{NewWalk, Source, Walk};
use crate::{kinds, open, sources};

const AT_ONCE: u32 = 200;
const CLAIM: Duration = Duration::from_secs(60);

#[data]
struct Found {
    file: String,
    version: String,
    name: String,
    title: String,
    media_type: String,
    size: i64,
    taken: i64,
}

impl Found {
    fn of(entry: &Entry) -> Option<Self> {
        Some(Self {
            file: entry.id.clone(),
            version: entry.version.clone(),
            name: entry.name.clone(),
            title: fold(&entry.name),
            media_type: kinds::media_type(entry)?.to_owned(),
            size: i64::try_from(entry.size).unwrap_or(i64::MAX),
            taken: entry.changed_at.unix_seconds(),
        })
    }
}

pub fn go_on() -> Result<bool> {
    let Some(walk) = claimed()? else {
        return begin();
    };
    if let Err(error) = step(&walk) {
        acloud::log::warn!("a folder is walked again later: {error}");
    }
    Ok(true)
}

fn step(walk: &Walk) -> Result<()> {
    let Some(source) = Source::query().filter(Source::ID.eq(walk.source)).first()? else {
        return Ok(());
    };
    if !open::is_for(&source.person, &source.folder)? {
        statement(r#"DELETE FROM "walk" WHERE "source" = $1"#)
            .bind(source.id)
            .execute()?;
        return sources::is_missing(source.id);
    }
    let listing = match files::children(Some(&walk.folder), walk.after.as_deref(), AT_ONCE) {
        Ok(listing) => listing,
        Err(error) if is_gone(&error) => return leave(&source, walk),
        Err(error) => return Err(error),
    };
    keep(&source, walk, &listing.entries)?;
    match listing.next {
        Some(after) => turn_page(walk, &after),
        None => leave(&source, walk),
    }
}

fn claimed() -> Result<Option<Walk>> {
    let now = Timestamp::now();
    statement(
        r#"UPDATE "walk" SET "due" = $1
           WHERE "id" = (SELECT "id" FROM "walk" WHERE "due" <= $2
                         ORDER BY "id" LIMIT 1 FOR UPDATE SKIP LOCKED)
           RETURNING "id", "source", "folder", "after", "round", "due""#,
    )
    .bind(now.plus(CLAIM))
    .bind(now)
    .one()
}

fn begin() -> Result<bool> {
    let begun: Option<Source> = statement(
        r#"UPDATE "source" SET "round" = "round" + 1, "again" = NULL, "begun" = $1
           WHERE "id" = (SELECT "id" FROM "source" WHERE "again" <= $1
                         AND NOT EXISTS (SELECT 1 FROM "walk" WHERE "walk"."source" = "source"."id")
                         ORDER BY "again" LIMIT 1 FOR UPDATE SKIP LOCKED)
           RETURNING "id", "person", "folder", "name", "round", "again", "walked", "gone", "used", "begun""#,
    )
    .bind(Timestamp::now())
    .one()?;
    let Some(source) = begun else {
        return Ok(false);
    };
    Walk::insert(NewWalk {
        source: source.id,
        folder: source.folder,
        after: None,
        round: source.round,
        due: Timestamp::now(),
    })?;
    Ok(true)
}

pub fn is_gone(error: &Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied)
}

fn keep(source: &Source, walk: &Walk, entries: &[Entry]) -> Result<()> {
    let folders = entries.iter().filter(|entry| entry.is_folder());
    Walk::insert_all(folders.map(|folder| NewWalk {
        source: source.id,
        folder: folder.id.clone(),
        after: None,
        round: walk.round,
        due: Timestamp::now(),
    }))?;
    let mut found: Vec<Found> = entries.iter().filter_map(Found::of).collect();
    let files: Vec<String> = found.iter().map(|found| found.file.clone()).collect();
    let open = open::for_person(&source.person, &files)?;
    found.retain(|found| open.contains(&found.file));
    if found.is_empty() {
        return Ok(());
    }
    let files: Vec<String> = open.into_iter().collect();
    put(source, found)?;
    statement(
        r#"INSERT INTO "within" ("photo", "source", "round")
           SELECT "id", $1, $2 FROM "photo"
           WHERE "person" = $3 AND "file" IN (SELECT jsonb_array_elements_text($4))
           ON CONFLICT ("photo", "source") DO UPDATE SET "round" = excluded."round""#,
    )
    .bind(source.id)
    .bind(walk.round)
    .bind(source.person.clone())
    .bind(Json(files))
    .execute()?;
    if walk.after.is_none() {
        acloud::live::changed(sources::subject(&source.person))?;
    }
    Ok(())
}

fn put(source: &Source, found: Vec<Found>) -> Result<()> {
    statement(
        r#"INSERT INTO "photo" ("person", "file", "version", "name", "media_type", "size", "state",
                "tries", "due", "taken", "width", "height", "seconds", "camera", "lens", "exposure",
                "glance", "favourite", "archived", "title", "place", "place_de", "words",
                "single", "compared", "print", "sum")
           SELECT $1, "f" ->> 'file', "f" ->> 'version', "f" ->> 'name', "f" ->> 'media_type',
                cast("f" ->> 'size' AS bigint), 'new', 0, $2, cast("f" ->> 'taken' AS bigint),
                0, 0, 0, '', '', '', '', false, false,
                "f" ->> 'title', '', '', '',
                $4, false, '', ''
           FROM jsonb_array_elements($3) AS "f"
           ON CONFLICT ("person", "file") DO UPDATE SET
                "gone" = NULL,
                "name" = excluded."name",
                "title" = excluded."title",
                "size" = excluded."size",
                "media_type" = excluded."media_type",
                "due" = excluded."due",
                "tries" = CASE WHEN "photo"."version" = excluded."version"
                               THEN "photo"."tries" ELSE 0 END,
                "state" = CASE WHEN "photo"."version" = excluded."version"
                               THEN "photo"."state" ELSE 'new' END,
                "version" = excluded."version"
           WHERE "photo"."gone" IS NOT NULL
              OR ("photo"."name", "photo"."title", "photo"."size", "photo"."media_type",
                  "photo"."version")
                 IS DISTINCT FROM (excluded."name", excluded."title", excluded."size",
                  excluded."media_type", excluded."version")"#,
    )
    .bind(source.person.clone())
    .bind(Timestamp::now())
    .bind(Json(found))
    .bind(source.walked)
    .execute()?;
    Ok(())
}

fn turn_page(walk: &Walk, after: &str) -> Result<()> {
    statement(r#"UPDATE "walk" SET "after" = $1, "due" = $2 WHERE "id" = $3"#)
        .bind(after.to_owned())
        .bind(Timestamp::now())
        .bind(walk.id)
        .execute()?;
    Ok(())
}

fn leave(source: &Source, walk: &Walk) -> Result<()> {
    statement(r#"DELETE FROM "walk" WHERE "id" = $1"#)
        .bind(walk.id)
        .execute()?;
    let is_done = Walk::query().filter(Walk::SOURCE.eq(source.id)).count()? == 0;
    if !is_done {
        return Ok(());
    }
    for left in [
        r#"DELETE FROM "within" WHERE "source" = $1 AND "round" < $2 AND EXISTS (
               SELECT 1 FROM "within" AS "other" WHERE "other"."photo" = "within"."photo"
               AND "other"."source" <> $1)"#,
        r#"UPDATE "photo" SET "gone" = now() WHERE "gone" IS NULL AND "id" IN (
               SELECT "photo" FROM "within" WHERE "source" = $1 AND "round" < $2)"#,
    ] {
        statement(left).bind(source.id).bind(walk.round).execute()?;
    }
    statement(r#"UPDATE "source" SET "walked" = true, "gone" = NULL WHERE "id" = $1"#)
        .bind(source.id)
        .execute()?;
    acloud::live::changed(sources::subject(&source.person))
}
