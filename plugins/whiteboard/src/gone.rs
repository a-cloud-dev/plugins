use std::collections::HashSet;
use std::time::Duration;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use crate::{ballots, clocks, model, remarks};

const KEPT: Duration = Duration::from_secs(400 * 24 * 60 * 60);
const MOST_AT_ONCE: i64 = 200;
const MOST_ASKED: usize = 30;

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

pub fn hidden(files: &[String]) -> Result<HashSet<String>> {
    let marked: Vec<(String,)> = statement(
        r#"SELECT "file" FROM "gone"
               WHERE "file" = ANY(ARRAY(SELECT jsonb_array_elements_text($1::jsonb)))"#,
    )
    .bind(Json(files.to_vec()))
    .rows()?;
    Ok(marked
        .into_iter()
        .enumerate()
        .filter(|(nth, (file,))| *nth >= MOST_ASKED || files::get(file).is_err())
        .map(|(_, (file,))| file)
        .collect())
}

pub fn forget_old() -> Result<()> {
    let old: Vec<(String,)> =
        statement(r#"SELECT "file" FROM "gone" WHERE "since" < $1 ORDER BY "since" LIMIT $2"#)
            .bind(Timestamp::now().minus(KEPT))
            .bind(MOST_AT_ONCE)
            .rows()?;
    old.iter().try_for_each(|(file,)| forget_unless_there(file))
}

fn forget_unless_there(file: &str) -> Result<()> {
    match files::get(file) {
        Ok(_) => return back(file),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied) => {}
        Err(_) => return Ok(()),
    }
    remarks::file_gone(file)?;
    ballots::file_gone(file)?;
    clocks::file_gone(file)?;
    model::file_gone(file)?;
    back(file)
}
