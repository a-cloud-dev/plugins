use acloud::db;
use acloud::prelude::*;

use super::calendars::reachable;
use super::fault::{Fault, Outcome};
use super::{Access, Calendar};

pub struct Offer {
    pub access: Access,
    pub is_listed: bool,
}

pub(super) fn mine() -> Result<Vec<Id>> {
    let rows = db::statement(r#"SELECT "calendar" FROM "listed" WHERE "person" = $1"#)
        .bind(me()?.id)
        .rows::<(Id,)>()?;
    Ok(rows.into_iter().map(|(calendar,)| calendar).collect())
}

pub(super) fn add(calendar: &Calendar, people: &[String]) -> Result<()> {
    for person in people.iter().filter(|person| **person != calendar.owner) {
        db::statement(
            r#"INSERT INTO "listed" ("person", "calendar") VALUES ($1, $2)
               ON CONFLICT ("tenant", "person", "calendar") DO NOTHING"#,
        )
        .bind(person.clone())
        .bind(calendar.id)
        .execute()?;
    }
    Ok(())
}

pub(super) fn drop_mine(calendar: &Calendar) -> Result<()> {
    db::statement(r#"DELETE FROM "listed" WHERE "calendar" = $1 AND "person" = $2"#)
        .bind(calendar.id)
        .bind(me()?.id)
        .execute()
        .map(drop)
}

fn offer(calendar: &Calendar, is_offered: bool) -> Result<()> {
    db::statement(r#"UPDATE "calendar" SET "offered" = $2 WHERE "id" = $1"#)
        .bind(calendar.id)
        .bind(is_offered)
        .execute()
        .map(drop)
}

pub(super) fn open_to_all(calendar: &Calendar) -> Result<()> {
    if calendar.offered {
        return Ok(());
    }
    add(calendar, &calendar.resource().people("busy")?)?;
    offer(calendar, true)
}

pub(super) fn close_to_all(calendar: &Calendar) -> Result<()> {
    db::statement(r#"DELETE FROM "listed" WHERE "calendar" = $1"#)
        .bind(calendar.id)
        .execute()?;
    offer(calendar, false)
}

pub fn offers() -> Result<Vec<Offer>> {
    let listed = mine()?;
    Ok(reachable()?
        .into_iter()
        .filter(|access| access.calendar.offered)
        .map(|access| Offer {
            is_listed: listed.contains(&access.calendar.id),
            access,
        })
        .collect())
}

pub fn list(access: &Access, is_listed: bool) -> Outcome<()> {
    if !access.calendar.offered {
        return Err(Fault::NotFound);
    }
    let calendar = &access.calendar;
    if is_listed {
        return Ok(add(calendar, &[me()?.id])?);
    }
    Ok(drop_mine(calendar)?)
}
