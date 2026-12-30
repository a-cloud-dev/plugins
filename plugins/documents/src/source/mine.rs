use std::time::Duration;

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use super::walk::{is_missing, keep_all, lose, others};
use super::{drop_source, never};

const FRESH: Duration = Duration::from_secs(60);
const FOLDERS_AT_ONCE: i64 = 10;

pub fn fresh() -> Timestamp {
    Timestamp::now().minus(FRESH)
}

pub fn look() -> Result<bool> {
    let person = me()?.id;
    let sources = statement(r#"SELECT "id", "folder" FROM "source" WHERE "person" = $1"#)
        .bind(person.clone())
        .rows::<(i64, String)>()?;
    for (source, folder) in sources {
        match files::get(&folder) {
            Ok(_) => {}
            Err(error) if is_missing(&error) => drop_source(source, &person)?,
            Err(error) => return Err(error),
        }
    }
    let old = statement(
        r#"SELECT "id", "folder", "run" FROM "place"
           WHERE "person" = $1 AND "mixed" AND "checked" < $2 ORDER BY "checked", "id" LIMIT $3"#,
    )
    .bind(person.clone())
    .bind(fresh())
    .bind(FOLDERS_AT_ONCE)
    .rows::<(i64, String, i64)>()?;
    let is_more = old.len() as i64 == FOLDERS_AT_ONCE;
    for (place, folder, run) in old {
        check(&person, (place, run), &folder)?;
    }
    Ok(is_more)
}

fn check(person: &str, (place, run): (i64, i64), folder: &str) -> Result<()> {
    let (entries, is_there) = match files::all(Some(folder)) {
        Ok(entries) => (entries, true),
        Err(error) if is_missing(&error) => (Vec::new(), false),
        Err(error) => return Err(error),
    };
    keep_all(&entries, person, (place, run))?;
    let seen: Vec<&str> = entries.iter().map(|entry| entry.id.as_str()).collect();
    let gone = statement(
        r#"SELECT d."id", w."file" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           WHERE d."person" = $1 AND d."place" = $2
             AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($3) AS s(file)
                             WHERE s.file = w."file")"#,
    )
    .bind(person.to_owned())
    .bind(place)
    .bind(Json(
        seen.iter()
            .map(|id| (*id).to_owned())
            .collect::<Vec<String>>(),
    ))
    .rows::<(i64, String)>()?;
    lose(&gone)?;
    statement(r#"UPDATE "place" SET "checked" = $2, "others" = $3 WHERE "id" = $1"#)
        .bind(place)
        .bind(if is_there {
            Timestamp::now()
        } else {
            never().plus(FRESH)
        })
        .bind(others(&entries))
        .execute()
        .map(|_| ())
}
