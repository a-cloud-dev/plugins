use acloud::db;
use acloud::prelude::*;
use acloud::sharing::Grantee;

use super::searching::close_for_search;
use super::tables::{NewOrphan, Orphan};
use super::{Calendar, drop_calendar};

fn word(grantee: &Grantee) -> String {
    match grantee {
        Grantee::User(id) => format!("u:{id}"),
        Grantee::Group(id) => format!("g:{id}"),
        _ => "*".to_owned(),
    }
}

fn held(calendar: Id) -> Result<Vec<String>> {
    let found = Orphan::query()
        .filter(Orphan::CALENDAR.eq(calendar))
        .all()?;
    Ok(found.into_iter().map(|one| one.grantee).collect())
}

pub fn is_orphan(calendar: Id) -> Result<bool> {
    Ok(!held(calendar)?.is_empty())
}

pub fn orphan(calendar: Id, grantees: &[Grantee]) -> Result<()> {
    let mut known = held(calendar)?;
    for grantee in grantees.iter().map(word) {
        if !known.contains(&grantee) {
            known.push(grantee.clone());
            Orphan::insert(NewOrphan { calendar, grantee })?;
        }
    }
    Ok(())
}

pub fn welcomed(calendar: Id, grantee: &Grantee) -> Result<()> {
    match is_orphan(calendar)? {
        true => orphan(calendar, std::slice::from_ref(grantee)),
        false => Ok(()),
    }
}

fn forgotten(calendar: Id, grantee: &str) -> Result<bool> {
    let removed = db::statement(r#"DELETE FROM "orphan" WHERE "calendar" = $1 AND "grantee" = $2"#)
        .bind(calendar)
        .bind(grantee.to_owned())
        .execute()?;
    Ok(removed > 0 && !is_orphan(calendar)?)
}

pub fn left(calendar: &Calendar, grantee: &Grantee) -> Result<()> {
    if !forgotten(calendar.id, &word(grantee))? {
        return Ok(());
    }
    close_for_search(calendar.id)
        .and_then(|()| calendar.resource().unregister())
        .unwrap_or_else(|why| acloud::log::warn!("{} is not let go: {why}", calendar.id));
    drop_calendar(calendar.id)
}

pub fn gone_from_all(grantee: &Grantee) -> Result<()> {
    let grantee = word(grantee);
    let found = Orphan::query()
        .filter(Orphan::GRANTEE.eq(grantee.clone()))
        .all()?;
    for one in found {
        if forgotten(one.calendar, &grantee)? {
            drop_calendar(one.calendar)?;
        }
    }
    Ok(())
}
