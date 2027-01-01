use std::collections::HashSet;
use std::time::Duration;

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;
use acloud::{ErrorKind, Standing, standing_of};

const KEPT: Duration = Duration::from_secs(30 * 24 * 60 * 60);
const AT_ONCE: usize = 500;

const PEOPLE_AT_ONCE: i64 = 100;

pub fn lose(file: &str) -> Result<()> {
    for lose in [
        r#"UPDATE "opened" SET "lost" = $2 WHERE "file" = $1 AND "lost" IS NULL"#,
        r#"UPDATE "place" SET "lost" = $2 WHERE "folder" = $1 AND "lost" IS NULL"#,
    ] {
        statement(lose)
            .bind(file.to_owned())
            .bind(Timestamp::now())
            .execute()?;
    }
    Ok(())
}

pub fn only_there<T>(rows: Vec<T>, file: impl Fn(&T) -> &str) -> Result<Vec<T>> {
    let asked: Vec<String> = rows.iter().map(|row| file(row).to_owned()).collect();
    let open = still(None, &asked)?;
    let there = rows.into_iter().filter(|row| open.contains(file(row)));
    Ok(there.collect())
}

fn still(person: Option<&str>, asked: &[String]) -> Result<HashSet<String>> {
    let mut open = HashSet::new();
    for some in asked.chunks(AT_ONCE) {
        match files::still(person, some) {
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied) => {}
            found => open.extend(found?),
        }
    }
    Ok(open)
}

pub fn look_over(last: &str) -> Result<Option<String>> {
    let people: Vec<(String,)> = statement(
        r#"SELECT "person" FROM "opened" WHERE "person" > $1
           UNION SELECT "person" FROM "place" WHERE "person" > $1
           ORDER BY "person" LIMIT $2"#,
    )
    .bind(last.to_owned())
    .bind(PEOPLE_AT_ONCE)
    .rows()?;
    let ids: Vec<&str> = people.iter().map(|(person,)| person.as_str()).collect();
    for (person, standing) in ids.iter().zip(standing_of(&ids)?) {
        let has_anything_open = look_at(person)?;
        if standing != Standing::Active && !has_anything_open {
            begin_again(person)?;
        }
        forget_long_lost(person)?;
    }
    Ok(people.into_iter().last().map(|(person,)| person))
}

fn look_at(person: &str) -> Result<bool> {
    let (mut last, mut has_anything_open) = (String::new(), false);
    loop {
        let files: Vec<(String,)> = statement(
            r#"SELECT "file" FROM "opened" WHERE "person" = $1 AND "file" > $2
               UNION SELECT "folder" FROM "place" WHERE "person" = $1 AND "folder" > $2
               ORDER BY 1 LIMIT $3"#,
        )
        .bind(person.to_owned())
        .bind(last)
        .bind(i64::try_from(AT_ONCE)?)
        .rows()?;
        let files: Vec<String> = files.into_iter().map(|(file,)| file).collect();
        let Some(newest) = files.last().cloned() else {
            return Ok(has_anything_open);
        };
        let open = still(Some(person), &files)?;
        has_anything_open |= !open.is_empty();
        note(person, files, open)?;
        last = newest;
    }
}

fn note(person: &str, asked: Vec<String>, open: HashSet<String>) -> Result<()> {
    let (there, away): (Vec<_>, Vec<_>) = asked.into_iter().partition(|file| open.contains(file));
    for found in [
        r#"UPDATE "opened" SET "lost" = NULL WHERE "person" = $1 AND "lost" IS NOT NULL
             AND "file" IN (SELECT jsonb_array_elements_text($2::jsonb))"#,
        r#"UPDATE "place" SET "lost" = NULL WHERE "person" = $1 AND "lost" IS NOT NULL
             AND "folder" IN (SELECT jsonb_array_elements_text($2::jsonb))"#,
    ] {
        statement(found)
            .bind(person.to_owned())
            .bind(Json(there.clone()))
            .execute()?;
    }
    for missed in [
        r#"UPDATE "opened" SET "lost" = $3 WHERE "person" = $1 AND "lost" IS NULL
             AND "file" IN (SELECT jsonb_array_elements_text($2::jsonb))"#,
        r#"UPDATE "place" SET "lost" = $3 WHERE "person" = $1 AND "lost" IS NULL
             AND "folder" IN (SELECT jsonb_array_elements_text($2::jsonb))"#,
    ] {
        statement(missed)
            .bind(person.to_owned())
            .bind(Json(away.clone()))
            .bind(Timestamp::now())
            .execute()?;
    }
    Ok(())
}

fn begin_again(person: &str) -> Result<()> {
    for begin_again in [
        r#"UPDATE "opened" SET "lost" = $2 WHERE "person" = $1 AND "lost" IS NOT NULL"#,
        r#"UPDATE "place" SET "lost" = $2 WHERE "person" = $1 AND "lost" IS NOT NULL"#,
    ] {
        statement(begin_again)
            .bind(person.to_owned())
            .bind(Timestamp::now())
            .execute()?;
    }
    Ok(())
}

fn forget_long_lost(person: &str) -> Result<()> {
    for forget in [
        r#"DELETE FROM "opened" WHERE "person" = $1 AND "lost" < $2"#,
        r#"DELETE FROM "place" WHERE "person" = $1 AND "lost" < $2"#,
    ] {
        statement(forget)
            .bind(person.to_owned())
            .bind(Timestamp::now().minus(KEPT))
            .execute()?;
    }
    Ok(())
}
