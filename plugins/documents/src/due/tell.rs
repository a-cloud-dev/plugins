use std::time::Duration;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::notifications::Notification;
use acloud::prelude::*;

use super::next_moment;
use crate::rules::{Thing, short, things_of};

const AT_ONCE: i64 = 10;
const FEW: usize = 3;
const LATER: Duration = Duration::from_secs(3_600);
const TOO_LATE: i64 = 30;

type Row = (i64, i64, bool);

pub fn is_waiting() -> Result<bool> {
    let waiting = statement(r#"SELECT EXISTS (SELECT 1 FROM "deadline" WHERE "at" <= $1)"#)
        .bind(Timestamp::now())
        .one::<(bool,)>()?;
    Ok(waiting.is_some_and(|(is_waiting,)| is_waiting))
}

fn next() -> Result<Option<(String, Vec<Row>)>> {
    let now = Timestamp::now();
    let person = statement(
        r#"SELECT d."person" FROM "deadline" t JOIN "document" d ON d."id" = t."document"
           WHERE t."at" <= $1 ORDER BY t."at", t."id" LIMIT 1"#,
    )
    .bind(now)
    .one::<(String,)>()?;
    let Some((person,)) = person else {
        return Ok(None);
    };
    let rows = statement(
        r#"SELECT t."document", t."day"::date - (now() AT TIME ZONE t."zone")::date + 0::bigint,
                  (now() AT TIME ZONE t."zone")::date - t."day"::date > $3
           FROM "deadline" t JOIN "document" d ON d."id" = t."document"
           WHERE d."person" = $1 AND t."at" <= $2 ORDER BY t."at", t."id" LIMIT $4"#,
    )
    .bind(person.clone())
    .bind(now)
    .bind(TOO_LATE)
    .bind(AT_ONCE)
    .rows::<Row>()?;
    Ok(Some((person, rows)))
}

fn put_off(told: &[i64], hidden: &[i64]) -> Result<()> {
    statement(concat!(
        r#"UPDATE "deadline" SET "at" = "#,
        next_moment!(
            r#""deadline"."day""#,
            r#""deadline"."ahead""#,
            r#""deadline"."zone""#
        ),
        r#" WHERE "document" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#
    ))
    .bind(Json(told.to_vec()))
    .execute()?;
    statement(
        r#"UPDATE "deadline" SET "at" = $2
           WHERE "document" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(hidden.to_vec()))
    .bind(Timestamp::now().plus(LATER))
    .execute()
    .map(|_| ())
}

fn kind(days: i64) -> &'static str {
    match days {
        ..0 => "due_over",
        0 => "due_today",
        1 => "due_tomorrow",
        _ => "due_soon",
    }
}

fn tell(person: &str, things: &[Thing], rows: &[Row]) -> Result<()> {
    let to = [person.to_owned()];
    if let Some((first, others)) = things.split_first().filter(|_| things.len() > FEW) {
        let all = Notification::new("due_many", first.subject(), "/?show=due");
        let all = others.iter().fold(all, |all, one| all.about(one.subject()));
        return all
            .key(format!("due-{}", first.document))
            .argument("count", things.len().to_string())
            .send(&to)
            .map(|_| ());
    }
    for thing in things {
        let row = rows
            .iter()
            .find(|(document, ..)| *document == thing.document);
        let days = row.map_or(0, |(_, days, _)| *days);
        let path = format!("/?one={}", thing.document);
        let one = Notification::new(kind(days), thing.subject(), path)
            .key(format!("due-{}", thing.document))
            .argument("title", short(&thing.title));
        let one = if days > 1 {
            one.argument("days", days.to_string())
        } else {
            one
        };
        one.send(&to)?;
    }
    Ok(())
}

pub fn tell_some() -> Result<bool> {
    let Some((person, rows)) = next()? else {
        return Ok(false);
    };
    let ids: Vec<i64> = rows.iter().map(|(document, ..)| *document).collect();
    let things = things_of(&person, &ids)?;
    let is_seen = |id: i64| things.iter().any(|thing| thing.document == id);
    let (hidden, told): (Vec<Row>, Vec<Row>) = rows
        .iter()
        .partition(|(document, _, is_late)| !is_seen(*document) && !is_late);
    let ids = |rows: Vec<Row>| -> Vec<i64> { rows.into_iter().map(|row| row.0).collect() };
    put_off(&ids(told), &ids(hidden))?;
    if things.is_empty() {
        return Ok(true);
    }
    if let Err(error) = tell(&person, &things, &rows) {
        if error.kind() == ErrorKind::Unavailable {
            return Err(error);
        }
        acloud::log::warn!("a reminder was not sent: {:?}", error.kind());
    }
    Ok(true)
}
