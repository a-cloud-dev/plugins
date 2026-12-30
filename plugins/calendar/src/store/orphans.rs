use acloud::db;
use acloud::prelude::*;
use acloud::sharing::Grantee;

use super::tables::{NewOrphan, Orphan};

const MARKER: &str = "-";
const ANY_GROUP: &str = "m:*";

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

fn note(calendar: Id, words: impl IntoIterator<Item = String>) -> Result<()> {
    let mut known = held(calendar)?;
    for grantee in words {
        if !known.contains(&grantee) {
            known.push(grantee.clone());
            Orphan::insert(NewOrphan { calendar, grantee })?;
        }
    }
    Ok(())
}

pub fn orphan(calendar: Id, grantees: &[Grantee]) -> Result<()> {
    let marker = std::iter::once(MARKER.to_owned());
    note(calendar, marker.chain(grantees.iter().map(word)))
}

fn appointment(grantee: &Grantee) -> String {
    match grantee {
        Grantee::User(id) => format!("m:{id}"),
        _ => ANY_GROUP.to_owned(),
    }
}

pub fn appointed(calendar: Id, grantee: &Grantee) -> Result<()> {
    note(calendar, [appointment(grantee)])
}

pub fn was_appointed(calendar: Id, person: &str) -> Result<bool> {
    let known = held(calendar)?;
    let own = appointment(&Grantee::User(person.to_owned()));
    Ok(known.iter().any(|one| *one == own || one == ANY_GROUP))
}

pub fn welcomed(calendar: Id, grantee: &Grantee, is_manager: bool) -> Result<()> {
    if !is_orphan(calendar)? {
        return Ok(());
    }
    orphan(calendar, std::slice::from_ref(grantee))?;
    match is_manager {
        true => appointed(calendar, grantee),
        false => Ok(()),
    }
}

fn forgotten(calendar: Id, grantee: &str) -> Result<()> {
    db::statement(r#"DELETE FROM "orphan" WHERE "calendar" = $1 AND "grantee" = $2"#)
        .bind(calendar)
        .bind(grantee.to_owned())
        .execute()
        .map(drop)
}

pub fn left(calendar: Id, grantee: &Grantee) -> Result<bool> {
    forgotten(calendar, &word(grantee))?;
    is_orphan(calendar)
}

fn dropped(word: String) -> Result<()> {
    let found = Orphan::query()
        .filter(Orphan::GRANTEE.eq(word.clone()))
        .all()?;
    found
        .into_iter()
        .try_for_each(|one| forgotten(one.calendar, &word))
}

pub fn without(grantee: &Grantee) -> Result<Vec<Id>> {
    dropped(word(grantee))?;
    if matches!(grantee, Grantee::User(_)) {
        dropped(appointment(grantee))?;
    }
    let orphans = Orphan::query()
        .filter(Orphan::GRANTEE.eq(MARKER.to_owned()))
        .all()?;
    Ok(orphans.into_iter().map(|one| one.calendar).collect())
}
pub fn taken(calendar: Id) -> Result<()> {
    db::statement(r#"DELETE FROM "orphan" WHERE "calendar" = $1"#)
        .bind(calendar)
        .execute()?;
    db::statement(r#"UPDATE "searched" SET "seq" = 0, "event" = 0 WHERE "calendar" = $1"#)
        .bind(calendar)
        .execute()
        .map(drop)
}
