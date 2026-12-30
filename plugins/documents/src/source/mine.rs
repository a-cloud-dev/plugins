use std::time::Duration;

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use super::gone::{hide, is_missing};
use super::never;
use super::reach::{REACH, agrees, check};

const FRESH: Duration = Duration::from_secs(60);
const FOLDERS_AT_ONCE: i64 = 200;

pub fn fresh() -> Timestamp {
    Timestamp::now().minus(FRESH)
}

pub fn look() -> Result<bool> {
    let person = me()?.id;
    let sources =
        statement(r#"SELECT "id", "folder" FROM "source" WHERE "person" = $1 AND NOT "is_out""#)
            .bind(person.clone())
            .rows::<(i64, String)>()?;
    let mut open = Vec::new();
    for (source, folder) in sources {
        let is_open = if folder == REACH {
            agrees()?
        } else {
            may_read(&folder)?
        };
        if is_open {
            open.push(source);
        } else {
            hide(source)?;
        }
    }
    let old = statement(
        r#"SELECT p."id", p."folder" FROM "place" p JOIN "source" s ON s."id" = p."source"
           WHERE p."person" = $1 AND p."mixed" AND coalesce(p."asked" < $2, true)
             AND s."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($4) AS e)
           ORDER BY p."folder" <> s."folder", p."asked" NULLS FIRST, p."id" LIMIT $3"#,
    )
    .bind(person)
    .bind(fresh())
    .bind(FOLDERS_AT_ONCE)
    .bind(Json(open))
    .rows::<(i64, String)>()?;
    let is_more = old.len() as i64 == FOLDERS_AT_ONCE;
    let mut answers: [Vec<i64>; 2] = Default::default();
    for (place, folder) in old {
        if folder == REACH {
            check(place)?;
            answers[1].push(place);
            continue;
        }
        answers[usize::from(may_read(&folder)?)].push(place);
    }
    let [closed, readable] = answers;
    note(closed, never())?;
    note(readable, Timestamp::now())?;
    Ok(is_more)
}

fn may_read(folder: &str) -> Result<bool> {
    match files::get(folder) {
        Ok(_) => Ok(true),
        Err(error) if is_missing(&error) => Ok(false),
        Err(error) => Err(error),
    }
}

fn note(places: Vec<i64>, checked: Timestamp) -> Result<()> {
    statement(
        r#"UPDATE "place" SET "checked" = $2, "asked" = $3
           WHERE "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(places))
    .bind(checked)
    .bind(Timestamp::now())
    .execute()
    .map(|_| ())
}
