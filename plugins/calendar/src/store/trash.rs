use acloud::db;
use acloud::prelude::*;

use super::events::text_in;
use super::roles::Sight;
use super::{Access, now};

const KEPT_SECONDS: i64 = 30 * 86_400;
const AT_ONCE: usize = 100;
const BYTES_AT_ONCE: i64 = 300_000;
const PIECE: &str = r#"SELECT substr("data", $2, $3) FROM "trash" WHERE "id" = $1"#;

pub struct Thrown {
    pub id: Id,
    pub calendar: String,
    pub uid: String,
    pub at: i64,
    pub data: String,
}

pub struct Page {
    pub thrown: Vec<Thrown>,
    pub next: Option<Id>,
}

type Row = (Id, Id, String, String, i32, i64);

pub(super) fn throw(event: Id) -> Result<()> {
    db::statement(
        r#"INSERT INTO "trash" ("calendar", "uid", "class", "size", "data", "at")
           SELECT "calendar", "uid", "class", "size", "data", $2 FROM "event"
           WHERE "id" = $1 AND "kind" IN ('VEVENT', 'VTODO')"#,
    )
    .bind(event)
    .bind(now())
    .execute()
    .map(drop)
}

pub(super) fn take_back(calendar: Id, uids: Vec<String>) -> Result<()> {
    db::statement(
        r#"DELETE FROM "trash" WHERE "calendar" = $1
             AND "uid" IN (SELECT jsonb_array_elements_text($2))"#,
    )
    .bind(calendar)
    .bind(Json(uids))
    .execute()
    .map(drop)
}

fn rows(all: &[Access], before: Id, limit: usize) -> Result<Vec<Row>> {
    let ids: Vec<Id> = all.iter().map(|access| access.calendar.id).collect();
    db::statement(
        r#"SELECT "id", "calendar", "uid", "class", "size", "at" FROM "trash"
           WHERE "calendar" IN (SELECT jsonb_array_elements_text($1)::bigint)
             AND "id" < $2 AND "at" >= $3 ORDER BY "id" DESC LIMIT $4"#,
    )
    .bind(Json(ids))
    .bind(before)
    .bind(now() - KEPT_SECONDS)
    .bind(i64::try_from(limit).unwrap_or(i64::MAX))
    .rows()
}

fn is_seen(all: &[Access], (_, calendar, _, class, ..): &Row) -> bool {
    let own = all.iter().find(|access| access.calendar.id == *calendar);
    own.is_some_and(|access| access.role.sight(class) == Sight::Full)
}

fn read((id, calendar, uid, _, _, at): Row) -> Result<Thrown> {
    Ok(Thrown {
        id,
        calendar: calendar.to_string(),
        uid,
        at,
        data: text_in(PIECE, id)?,
    })
}

pub fn thrown(all: &[Access], before: Option<Id>) -> Result<Page> {
    let before = before.unwrap_or(Id::from(i64::MAX));
    let found = rows(all, before, AT_ONCE + 1)?;
    let mut bytes = 0;
    let fitting = found.iter().take(AT_ONCE).take_while(|row| {
        let is_first = bytes == 0;
        bytes += i64::from(row.4).max(1);
        is_first || bytes <= BYTES_AT_ONCE
    });
    let count = fitting.count();
    let next = (count < found.len()).then(|| found[count - 1].0);
    let shown = found.into_iter().take(count);
    let thrown = shown.filter(|row| is_seen(all, row)).map(read);
    Ok(Page {
        thrown: thrown.collect::<Result<_>>()?,
        next,
    })
}

pub fn one_thrown(all: &[Access], id: Id) -> Result<Thrown> {
    let found = rows(all, Id::from(i64::from(id).saturating_add(1)), 1)?;
    let found = found
        .into_iter()
        .find(|row| row.0 == id && is_seen(all, row));
    read(found.ok_or_else(Error::not_found)?)
}

pub fn drop_thrown(all: &[Access], id: Option<Id>) -> Result<()> {
    if let Some(id) = id {
        let found = one_thrown(all, id)?;
        return db::statement(r#"DELETE FROM "trash" WHERE "id" = $1"#)
            .bind(found.id)
            .execute()
            .map(drop);
    }
    for access in all {
        let hidden = ["PRIVATE", "CONFIDENTIAL"]
            .into_iter()
            .filter(|class| access.role.sight(class) != Sight::Full)
            .map(str::to_owned);
        db::statement(
            r#"DELETE FROM "trash" WHERE "calendar" = $1
                 AND "class" NOT IN (SELECT jsonb_array_elements_text($2))"#,
        )
        .bind(access.calendar.id)
        .bind(Json(hidden.collect::<Vec<String>>()))
        .execute()?;
    }
    Ok(())
}

pub fn drop_old_trash() -> Result<()> {
    db::statement(r#"DELETE FROM "trash" WHERE "at" < $1"#)
        .bind(now() - KEPT_SECONDS)
        .execute()
        .map(drop)
}

pub fn thrown_of(access: &Access, uid: &str) -> Result<String> {
    access.require_write()?;
    let found = db::statement(
        r#"SELECT "id", "class" FROM "trash"
           WHERE "calendar" = $1 AND "uid" = $2 AND "at" >= $3 ORDER BY "id" DESC LIMIT 1"#,
    )
    .bind(access.calendar.id)
    .bind(uid.to_owned())
    .bind(now() - KEPT_SECONDS)
    .one::<(Id, String)>()?;
    let (id, class) = found.ok_or_else(Error::not_found)?;
    if access.role.sight(&class) != Sight::Full {
        return Err(Error::not_found());
    }
    text_in(PIECE, id)
}
