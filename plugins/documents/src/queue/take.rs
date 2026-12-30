use std::time::Duration;

use acloud::blobs;
use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use super::pages::{fail, forget_picture, whole};
use super::{MOST_BYTES, MOST_PAGES, Task, Work, reason};
use crate::opened::Opened;
use crate::order;
use crate::parts;
use crate::pdf::Trouble;

const CLAIM: Duration = Duration::from_secs(5 * 60);
const MOST_TRIES: i64 = 3;
const PAGES_AT_ONCE: i64 = 8;
const LEAST_LETTERS: i64 = 20;
const PAUSE: Duration = Duration::from_secs(5);

type Taken = (i64, String, i64, i64);

pub fn take() -> Result<Option<Task>> {
    let taken: Option<Taken> = statement(
        r#"UPDATE "paper" SET "state" = 'reading', "due" = $1, "tries" = "tries" + 1
           WHERE "id" = (SELECT "id" FROM "paper"
                         WHERE "state" IN ('waiting', 'reading') AND "due" <= $2
                         ORDER BY "state", "turn", "id" LIMIT 1 FOR UPDATE SKIP LOCKED)
           RETURNING "id", "version", "pages", "tries""#,
    )
    .bind(Timestamp::now().plus(CLAIM))
    .bind(Timestamp::now())
    .one()?;
    let Some((paper, version, pages, tries)) = taken else {
        return Ok(None);
    };
    let work = if pages == 0 {
        Work::Open
    } else {
        next_work(paper, (pages, tries))?
    };
    let task = Task {
        paper,
        version,
        work,
    };
    if tries <= MOST_TRIES {
        return Ok(Some(task));
    }
    match &task.work {
        Work::Open => {
            fail(paper, reason::STOPPED)?;
            return take();
        }
        Work::Words { from: page, .. } | Work::Scan { page } => super::skip(paper, *page)?,
        Work::Close => {}
    }
    Ok(Some(Task {
        work: next_work(paper, (pages, 1))?,
        ..task
    }))
}

pub fn resume() -> Result<()> {
    statement(r#"UPDATE "paper" SET "due" = $1 WHERE "state" = 'reading' AND "due" > $1"#)
        .bind(Timestamp::now())
        .execute()
        .map(|_| ())
}

pub fn is_due_soon(within: Duration) -> Result<bool> {
    let found = statement(
        r#"SELECT "id" FROM "paper"
           WHERE "state" IN ('waiting', 'reading') AND "due" <= $1 LIMIT 1"#,
    )
    .bind(Timestamp::now().plus(within))
    .one::<(i64,)>()?;
    Ok(found.is_some())
}

fn next_work(paper: i64, (pages, tries): (i64, i64)) -> Result<Work> {
    let seen = statement(
        r#"SELECT count(*), min("number") FILTER (WHERE "state" = 'scan')
           FROM "sheet" WHERE "paper" = $1"#,
    )
    .bind(paper)
    .one::<(i64, Option<i64>)>()?;
    let (seen, scan) = seen.unwrap_or_default();
    Ok(match scan {
        _ if seen < pages => Work::Words {
            from: seen,
            many: if tries > 1 { 1 } else { PAGES_AT_ONCE },
        },
        Some(page) => Work::Scan { page },
        None => Work::Close,
    })
}

pub fn open(paper: i64) -> Result<()> {
    let held = statement(r#"SELECT "file" FROM "paper" WHERE "id" = $1"#)
        .bind(paper)
        .one::<(String,)>()?;
    let Some((file,)) = held else {
        return Ok(());
    };
    forget_picture(paper)?;
    order::forget(paper)?;
    statement(r#"DELETE FROM "sheet" WHERE "paper" = $1"#)
        .bind(paper)
        .execute()?;
    let entry = match files::get(&file) {
        Ok(entry) => entry,
        Err(error) if crate::source::is_missing(&error) => {
            return statement(r#"DELETE FROM "paper" WHERE "id" = $1"#)
                .bind(paper)
                .execute()
                .map(|_| ());
        }
        Err(error) => return Err(error),
    };
    if entry.size > MOST_BYTES {
        return fail(paper, reason::LARGE);
    }
    let bytes = whole(&entry.open()?)?;
    let print = blake3::hash(&bytes).to_hex().to_string();
    let pages = match Opened::open(bytes).and_then(|opened| opened.pages()) {
        Ok(pages) => i64::try_from(pages).unwrap_or(MOST_PAGES),
        Err(Trouble::Locked) => return fail(paper, reason::LOCKED),
        Err(Trouble::Damaged) => return fail(paper, reason::DAMAGED),
        Err(Trouble::TooLarge) => return fail(paper, reason::LARGE),
    };
    statement(
        r#"UPDATE "paper" SET "version" = $2, "pages" = $3, "print" = $4, "tries" = 0,
               "reason" = NULL, "due" = $5 WHERE "id" = $1"#,
    )
    .bind(paper)
    .bind(entry.version)
    .bind(pages.min(MOST_PAGES))
    .bind(print)
    .bind(Timestamp::now())
    .execute()
    .map(|_| ())
}

pub fn try_again(paper: i64) -> Result<()> {
    statement(r#"UPDATE "paper" SET "due" = $2 WHERE "id" = $1 AND "state" = 'reading'"#)
        .bind(paper)
        .bind(Timestamp::now().plus(PAUSE))
        .execute()
        .map(|_| ())
}

pub fn close(paper: i64) -> Result<()> {
    statement(
        r#"UPDATE "paper" SET "state" = $2, "due" = $3, "tries" = 0,
               "wordless" = "wordless" AND NOT EXISTS (SELECT 1 FROM "sheet"
                   WHERE "paper" = $1 AND "state" = 'failed') AND coalesce((SELECT sum(length("text")) FROM "sheet"
                   WHERE "paper" = $1), 0) < $4,
               "reason" = (SELECT CASE WHEN count(*) FILTER (WHERE "state" = 'failed') = 0 THEN NULL
                   WHEN count(*) FILTER (WHERE "state" = 'failed') = count(*) THEN 'stopped'
                   ELSE 'pages' END FROM "sheet" WHERE "paper" = $1)
           WHERE "id" = $1"#,
    )
    .bind(paper)
    .bind("done".to_owned())
    .bind(Timestamp::now())
    .bind(LEAST_LETTERS)
    .execute()?;
    parts::tell(order::ORDER, "")
}

pub fn release(blob: &str) {
    if let Err(error) = blobs::release(blob) {
        acloud::log::info!("a page picture was gone already: {:?}", error.kind());
    }
}
