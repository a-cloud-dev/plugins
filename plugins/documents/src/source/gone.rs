use std::time::Duration;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use super::{look_again, never};
use crate::queue::release;

const DAY: Duration = Duration::from_secs(24 * 3_600);
const KEPT: Duration = Duration::from_secs(365 * 24 * 3_600);
const AT_ONCE: i64 = 200;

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
    let mut elsewhere = Vec::new();
    for (document, file) in documents {
        match files::get(file) {
            Ok(_) => elsewhere.push(*document),
            Err(error) if is_gone(&error) => gone.push((*document, file.clone())),
            Err(error) if is_missing(&error) => elsewhere.push(*document),
            Err(error) => return Err(error),
        }
    }
    put_away(&elsewhere)?;
    put_away(
        &gone
            .iter()
            .map(|(document, _)| *document)
            .collect::<Vec<_>>(),
    )?;
    forget_words(&gone.into_iter().map(|(_, file)| file).collect::<Vec<_>>())?;
    if elsewhere.is_empty() {
        Ok(())
    } else {
        look_again()
    }
}

pub fn lose_file(file: &str) -> Result<()> {
    statement(
        r#"UPDATE "document" SET "place" = 0, "lost" = coalesce("document"."lost", $2)
           FROM "paper" w WHERE w."id" = "document"."paper" AND w."file" = $1"#,
    )
    .bind(file.to_owned())
    .bind(Timestamp::now())
    .execute()?;
    forget_words(&[file.to_owned()])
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
        .bind(Json(places.to_vec()))
        .bind(Timestamp::now())
        .bind(AT_ONCE)
        .rows()?;
    if lost.is_empty() {
        return Ok(());
    }
    forget_words(&lost.into_iter().map(|(file,)| file).collect::<Vec<_>>())?;
    lose_places(places)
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
