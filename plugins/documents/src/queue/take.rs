use std::time::Duration;

use acloud::ErrorKind;
use acloud::blobs;
use acloud::db::statement;
use acloud::prelude::*;

use super::pages::{fail, forget_picture, whole};
use super::{MOST_BYTES, MOST_PAGES, Task, Work, reason};
use crate::opened::Opened;
use crate::order;
use crate::parts;
use crate::pdf::Trouble;
use crate::source::{PAPERS, is_gone, lose_file, opened, still};

const CLAIM: Duration = Duration::from_secs(5 * 60);
const MOST_TRIES: i64 = 3;
const AGAIN_AT_ONCE: i64 = 200;
const PAGES_AT_ONCE: i64 = 8;
const LETTERS_AT_ONCE: i64 = 24_000;
const LEAST_LETTERS: i64 = 20;
const PAUSE: Duration = Duration::from_secs(5);
const OUTAGE: Duration = Duration::from_secs(60);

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
        Work::Words { from: page, .. } | Work::Scan { page } | Work::Mark { page } => {
            super::skip(paper, *page)?
        }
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

fn at_once(tries: i64, letters: i64) -> i64 {
    if tries > 1 {
        return 1;
    }
    (LETTERS_AT_ONCE / letters.max(1)).clamp(1, PAGES_AT_ONCE)
}

fn next_work(paper: i64, (pages, tries): (i64, i64)) -> Result<Work> {
    let seen = statement(
        r#"SELECT count(*), min("number") FILTER (WHERE "state" = 'scan'),
                  min("number") FILTER (WHERE "state" = 'mark'),
                  (SELECT length("text")::bigint FROM "sheet" WHERE "paper" = $1
                   ORDER BY "number" DESC LIMIT 1)
           FROM "sheet" WHERE "paper" = $1"#,
    )
    .bind(paper)
    .one::<(i64, Option<i64>, Option<i64>, Option<i64>)>()?;
    let (seen, scan, mark, letters) = seen.unwrap_or_default();
    Ok(match (scan, mark) {
        _ if seen < pages => Work::Words {
            from: seen,
            many: at_once(tries, letters.unwrap_or_default()),
        },
        (_, Some(page)) => Work::Mark { page },
        (Some(page), None) => Work::Scan { page },
        (None, None) => Work::Close,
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
    let entry = match opened(&file) {
        Ok(entry) => entry,
        Err(error) if is_gone(&error) => return lose_file(&file),
        Err(error) => return Err(error),
    };
    if entry.size > MOST_BYTES {
        return fail(paper, reason::LARGE);
    }
    let bytes = whole(&entry.blob)?;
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

fn is_outage(error: &Error) -> bool {
    matches!(error.kind(), ErrorKind::Unavailable | ErrorKind::Denied)
}

pub fn is_out(paper: i64) -> Result<bool> {
    let held = statement(r#"SELECT "file" FROM "paper" WHERE "id" = $1"#)
        .bind(paper)
        .one::<(String,)>()?;
    let asked = held.map(|(file,)| opened(&file)?.blob.read(0, 1));
    Ok(asked.is_some_and(|asked| asked.is_err_and(|error| is_outage(&error))))
}

pub fn try_again(paper: i64, is_out: bool) -> Result<()> {
    statement(
        r#"UPDATE "paper" SET "due" = $2, "tries" = greatest("tries" - $3, 0)
           WHERE "id" = $1 AND "state" = 'reading'"#,
    )
    .bind(paper)
    .bind(Timestamp::now().plus(if is_out { OUTAGE } else { PAUSE }))
    .bind(i64::from(is_out))
    .execute()
    .map(|_| ())
}

pub fn read_again(ids: &[i64]) -> Result<()> {
    let papers: Vec<(i64, String)> = statement(
        r#"SELECT DISTINCT w."id", w."file" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           JOIN "place" p ON p."id" = d."place"
           WHERE d."person" = $1 AND p."person" = $1 AND w."state" IN ('failed', 'done')
             AND w."reason" IS NOT NULL
             AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e) LIMIT $3"#,
    )
    .bind(me()?.id)
    .bind(Json(ids.to_vec()))
    .bind(AGAIN_AT_ONCE)
    .rows()?;
    let files: Vec<String> = papers.iter().map(|(_, file)| file.clone()).collect();
    let seen = still(None, &files)?;
    let open = papers.into_iter().filter(|(_, file)| seen.contains(file));
    let open: Vec<i64> = open.map(|(paper, _)| paper).collect();
    statement(
        r#"UPDATE "paper" SET "state" = 'waiting', "reason" = NULL, "tries" = 0, "pages" = 0,
               "due" = $2
           WHERE "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(open))
    .bind(Timestamp::now())
    .execute()?;
    parts::tell(PAPERS, "")
}

pub fn close(paper: i64) -> Result<()> {
    statement(
        r#"UPDATE "paper" SET "state" = $2, "due" = $3, "tries" = 0,
               "wordless" = "wordless" AND NOT EXISTS (SELECT 1 FROM "sheet"
                   WHERE "paper" = $1 AND ("state" = 'failed' OR "codes" <> '')) AND coalesce((SELECT sum(length("text")) FROM "sheet"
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dense_pages_are_read_one_by_one() {
        let many = [(1, 0), (1, 2_500), (1, 6_000), (1, 16_500), (2, 0)];
        assert_eq!(
            many.map(|(tries, letters)| at_once(tries, letters)),
            [8, 8, 4, 1, 1]
        );
    }

    #[test]
    fn only_an_outage_gives_the_try_back() {
        let told = [
            ErrorKind::Unavailable,
            ErrorKind::Denied,
            ErrorKind::NotFound,
            ErrorKind::Limit,
        ];
        let told = told.map(|kind| is_outage(&Error::new(kind, "no")));
        assert_eq!(told, [true, true, false, false]);
    }
}
