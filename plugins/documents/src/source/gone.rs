use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use super::reach::REACH;
use super::rest::stop_the_clock;
use super::sight::still;
use super::{look_again, never};
use crate::queue::release;

const HOUR: Duration = Duration::from_secs(3_600);
const DAY: Duration = Duration::from_secs(24 * 3_600);
const KEPT: Duration = Duration::from_secs(365 * 24 * 3_600);
const AT_ONCE: i64 = 200;
pub const PLACES_AT_ONCE: i64 = 2_000;

pub fn is_missing(error: &Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied)
}

pub fn is_gone(error: &Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound)
}

pub fn hide(source: i64) -> Result<()> {
    statement(
        r#"UPDATE "place" SET "mixed" = true, "checked" = $2, "asked" = NULL WHERE "source" = $1"#,
    )
    .bind(source)
    .bind(never())
    .execute()?;
    look_within_an_hour(source)
}

pub fn look_within_an_hour(source: i64) -> Result<()> {
    statement(r#"UPDATE "source" SET "due" = least("due", $2) WHERE "id" = $1"#)
        .bind(source)
        .bind(Timestamp::now().plus(HOUR))
        .execute()
        .map(|_| ())
}

fn put_away(documents: &[i64]) -> Result<()> {
    statement(
        r#"UPDATE "document" SET "place" = 0, "lost" = coalesce("lost", $2)
           WHERE "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(documents.to_vec()))
    .bind(Timestamp::now())
    .execute()
    .map(|_| ())
}

pub fn lose(documents: &[(i64, String)]) -> Result<()> {
    let mut gone = Vec::new();
    let mut is_elsewhere = false;
    for (_, file) in documents {
        match files::get(file) {
            Err(error) if is_gone(&error) => gone.push(file.clone()),
            Err(error) if !is_missing(&error) => return Err(error),
            _ => is_elsewhere = true,
        }
    }
    let read = read_by_consent(&gone)?;
    gone.retain(|file| !read.contains(file));
    put_away(
        &documents
            .iter()
            .map(|(document, _)| *document)
            .collect::<Vec<_>>(),
    )?;
    forget_words(&gone)?;
    if is_elsewhere || !read.is_empty() {
        look_again()
    } else {
        Ok(())
    }
}

fn read_by_consent(files: &[String]) -> Result<BTreeSet<String>> {
    let pairs: Vec<(String, String)> = statement(
        r#"SELECT d."person", w."file" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           JOIN "source" s ON s."person" = d."person" AND s."folder" = $2 AND NOT s."is_out"
           WHERE w."file" IN (SELECT jsonb_array_elements_text($1))"#,
    )
    .bind(Json(files.to_vec()))
    .bind(REACH.to_owned())
    .rows()?;
    let mut asked: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (person, file) in pairs {
        asked.entry(person).or_default().push(file);
    }
    let mut read = BTreeSet::new();
    for (person, files) in asked {
        match still(Some(&person), &files) {
            Ok(files) => read.extend(files),
            Err(error) if is_missing(&error) => read.extend(files),
            Err(error) => return Err(error),
        }
    }
    Ok(read)
}

pub fn lose_file(file: &str) -> Result<()> {
    statement(
        r#"UPDATE "document" SET "place" = 0, "lost" = coalesce("document"."lost", $2)
           FROM "paper" w WHERE w."id" = "document"."paper" AND w."file" = $1"#,
    )
    .bind(file.to_owned())
    .bind(Timestamp::now())
    .execute()?;
    forget_unread(vec![file.to_owned()])
}

pub fn lose_source(source: i64) -> Result<()> {
    let mut after = 0;
    loop {
        let places: Vec<(i64,)> = statement(
            r#"SELECT "id" FROM "place" WHERE "source" = $1 AND "id" > $2 ORDER BY "id" LIMIT $3"#,
        )
        .bind(source)
        .bind(after)
        .bind(PLACES_AT_ONCE)
        .rows()?;
        let Some((last,)) = places.last() else {
            return Ok(());
        };
        after = *last;
        lose_places(&places.into_iter().map(|(place,)| place).collect::<Vec<_>>())?;
    }
}

pub fn lose_places(places: &[i64]) -> Result<()> {
    let lost = statement(
        r#"UPDATE "document" SET "place" = 0, "lost" = coalesce("document"."lost", $2)
           FROM "paper" w WHERE w."id" = "document"."paper"
             AND "document"."place" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)
             AND "document"."id" IN (SELECT "id" FROM "document"
                 WHERE "place" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e) LIMIT $3)
           RETURNING w."file""#,
    );
    let lost: Vec<(String,)> = lost
        .bind(Json(
            places
                .iter()
                .flat_map(|place| [*place, -place])
                .collect::<Vec<_>>(),
        ))
        .bind(Timestamp::now())
        .bind(AT_ONCE)
        .rows()?;
    if lost.is_empty() {
        return Ok(());
    }
    forget_unread(lost.into_iter().map(|(file,)| file).collect())?;
    lose_places(places)
}

fn forget_unread(mut files: Vec<String>) -> Result<()> {
    let read = read_by_consent(&files)?;
    files.retain(|file| !read.contains(file));
    forget_words(&files)
}

fn forget_words(files: &[String]) -> Result<()> {
    if files.is_empty() {
        return Ok(());
    }
    let papers: Vec<(i64, Option<String>)> = statement(
        r#"SELECT w."id", w."picture" FROM "paper" w
           WHERE w."file" IN (SELECT jsonb_array_elements_text($1)) AND w."state" <> 'gone'
             AND NOT EXISTS (SELECT 1 FROM "document" d
                 WHERE d."paper" = w."id" AND d."lost" IS NULL)"#,
    )
    .bind(Json(files.to_vec()))
    .rows()?;
    empty(papers)
}

fn empty(papers: Vec<(i64, Option<String>)>) -> Result<()> {
    let ids: Vec<i64> = papers.iter().map(|(paper, _)| *paper).collect();
    for picture in papers.iter().filter_map(|(_, picture)| picture.as_deref()) {
        release(picture);
    }
    statement(
        r#"DELETE FROM "sheet" WHERE "paper" IN
           (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(ids.clone()))
    .execute()?;
    statement(
        r#"UPDATE "paper" SET "state" = 'gone', "version" = '', "reason" = NULL, "tries" = 0,
               "pages" = 0, "print" = NULL, "picture" = NULL, "day" = NULL, "facts" = NULL,
               "traits" = NULL, "told" = 0
           WHERE "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(ids))
    .execute()
    .map(|_| ())
}

pub fn tidy() -> Result<()> {
    crate::export::tidy()?;
    stop_the_clock(Timestamp::now().minus(KEPT))?;
    statement(r#"DELETE FROM "document" WHERE "place" = 0 AND "lost" < $1"#)
        .bind(Timestamp::now().minus(KEPT))
        .execute()?;
    let stale: Vec<(i64, Option<String>)> = statement(
        r#"SELECT w."id", w."picture" FROM "paper" w WHERE w."state" <> 'gone'
             AND EXISTS (SELECT 1 FROM "document" d WHERE d."paper" = w."id")
             AND NOT EXISTS (SELECT 1 FROM "document" d WHERE d."paper" = w."id"
                 AND (d."lost" IS NULL OR d."lost" > $1)) LIMIT $2"#,
    )
    .bind(Timestamp::now().minus(DAY))
    .bind(AT_ONCE)
    .rows()?;
    empty(stale)?;
    super::drop_unheld()
}

#[cfg(test)]
mod tests {
    use acloud::{Error, ErrorKind};

    use super::{is_gone, is_missing};

    #[test]
    fn only_what_is_not_there_counts_as_gone() {
        let told = [
            ErrorKind::NotFound,
            ErrorKind::Denied,
            ErrorKind::Unavailable,
        ];
        let told = told.map(|kind| Error::new(kind, "no"));
        assert_eq!(told.each_ref().map(is_gone), [true, false, false]);
        assert_eq!(told.each_ref().map(is_missing), [true, true, false]);
    }
}
