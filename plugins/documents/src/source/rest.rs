use acloud::db::statement;
use acloud::files::{self, ReadingState};
use acloud::prelude::*;

use super::reach::REACH;
use super::sight::still;

const AT_ONCE: i64 = 200;

fn is_shut_out(person: &str) -> Result<bool> {
    let roots: Vec<(String,)> = statement(
        r#"SELECT "folder" FROM "source" WHERE "person" = $1 AND NOT "is_out"
           ORDER BY "id" LIMIT $2"#,
    )
    .bind(person.to_owned())
    .bind(AT_ONCE)
    .rows()?;
    if roots.is_empty() {
        return Ok(false);
    }
    let folders: Vec<String> = roots
        .iter()
        .filter(|(folder,)| folder != REACH)
        .map(|(folder,)| folder.clone())
        .collect();
    let is_reaching =
        folders.len() < roots.len() && files::reading(Some(person))?.state == ReadingState::Given;
    Ok(!is_reaching && still(Some(person), &folders)?.is_empty())
}

pub fn stop_the_clock(before: Timestamp) -> Result<()> {
    let people: Vec<(String,)> = statement(
        r#"SELECT DISTINCT "person" FROM "document" WHERE "place" = 0 AND "lost" < $1 LIMIT $2"#,
    )
    .bind(before)
    .bind(AT_ONCE)
    .rows()?;
    for (person,) in people {
        if is_shut_out(&person)? {
            statement(
                r#"UPDATE "document" SET "lost" = $2
                   WHERE "person" = $1 AND "place" = 0 AND "lost" IS NOT NULL"#,
            )
            .bind(person)
            .bind(Timestamp::now())
            .execute()?;
        }
    }
    Ok(())
}
