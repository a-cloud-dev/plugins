use acloud::directory::{self, Party, PartyKind};
use acloud::prelude::*;
use acloud::sharing::Grantee;

use crate::context::Caller;
use crate::frame::{Status, status_of, statuses};
use crate::live;
use crate::tables::Profile;

const MOST_FOUND: u32 = 50;
const PRESENCES: [&str; 6] = ["available", "busy", "dnd", "back", "away", "offline"];

#[data]
pub struct PersonLine {
    pub id: String,
    pub name: String,
    pub status: Status,
}

#[data]
pub struct WantedStatus {
    pub emoji: String,
    pub words: String,
    pub until: Option<Timestamp>,
}

pub fn find(caller: &Caller, text: &str) -> Result<Vec<PersonLine>> {
    let mut found = anybody(text)?;
    found.retain(|person| person.id != caller.id);
    Ok(found)
}

pub fn anybody(text: &str) -> Result<Vec<PersonLine>> {
    let mut found = directory::find(text.trim().trim_start_matches('@'), MOST_FOUND)?;
    found.retain(|party| party.kind == PartyKind::User);
    with_status(found)
}

pub fn known(ids: &[String]) -> Result<Vec<PersonLine>> {
    let wanted: Vec<Grantee> = ids.iter().cloned().map(Grantee::User).collect();
    let mut found = directory::lookup(&wanted)?;
    found.sort_by_key(|party| ids.iter().position(|id| *id == party.id));
    with_status(found)
}

fn with_status(found: Vec<Party>) -> Result<Vec<PersonLine>> {
    let ids: Vec<String> = found.iter().map(|party| party.id.clone()).collect();
    let mut known = statuses(&ids)?;
    Ok(found
        .into_iter()
        .map(|party| PersonLine {
            status: known.remove(&party.id).unwrap_or_default(),
            id: party.id,
            name: party.name,
        })
        .collect())
}

pub fn named(caller: &Caller, name: &str) -> Result<PersonLine> {
    let wanted = name.trim().trim_start_matches('@').to_lowercase();
    let mut found = find(caller, &wanted)?;
    let exact = found
        .iter()
        .position(|person| person.name.to_lowercase() == wanted);
    match (exact, found.len()) {
        (Some(at), _) => Ok(found.swap_remove(at)),
        (None, 1) => Ok(found.swap_remove(0)),
        _ => Err(Error::invalid("problem.unknownPerson")),
    }
}

fn change(caller: &Caller, change: impl FnOnce(&mut Profile)) -> Result<Status> {
    acloud::db::statement(
        r#"INSERT INTO "profile" ("person", "emoji", "words", "presence") VALUES ($1, '', '', 'available')
            ON CONFLICT ("person") DO NOTHING"#,
    )
    .bind(caller.id.clone())
    .execute()?;
    let mut profile = Profile::query()
        .filter(Profile::PERSON.eq(caller.id.as_str()))
        .first()?
        .ok_or_else(Error::not_found)?;
    change(&mut profile);
    let profile = profile.update()?;
    live::inbox_changed(&caller.id)?;
    live::inboxes_changed(&crate::messenger::partners(caller)?)?;
    Ok(status_of(&profile))
}

pub fn set_status(caller: &Caller, wanted: WantedStatus) -> Result<()> {
    if wanted.words.chars().count() > 100 || wanted.emoji.chars().count() > 8 {
        return Err(Error::invalid("problem.tooLong"));
    }
    change(caller, |profile| {
        profile.emoji = wanted.emoji;
        profile.words = wanted.words.trim().to_owned();
        profile.until = wanted.until;
    })
    .map(drop)
}

pub fn set_presence(caller: &Caller, presence: &str) -> Result<()> {
    if !PRESENCES.contains(&presence) {
        return Err(Error::invalid("problem.state"));
    }
    change(caller, |profile| presence.clone_into(&mut profile.presence))?;
    crate::lookout::seen(caller)
}

pub fn forget(person: &str) -> Result<()> {
    crate::messenger::forget(person)?;
    crate::programs::forget(person)?;
    crate::stations::forget(person)?;
    crate::lookout::forget(person)?;
    for forgotten in [
        r#"DELETE FROM "profile" WHERE "person" = $1"#,
        r#"DELETE FROM "pulse" WHERE "person" = $1"#,
        r#"DELETE FROM "placement" WHERE "person" = $1"#,
        r#"DELETE FROM "shelf" WHERE "person" = $1"#,
        r#"DELETE FROM "saved" WHERE "person" = $1"#,
        r#"DELETE FROM "follow" WHERE "person" = $1"#,
        r#"DELETE FROM "draft" WHERE "person" = $1"#,
        r#"DELETE FROM "wish" WHERE "person" = $1"#,
        r#"DELETE FROM "notice" WHERE "person" = $1"#,
        r#"DELETE FROM "teammate" WHERE "person" = $1"#,
        r#"DELETE FROM "seat" WHERE "person" = $1"#,
        r#"DELETE FROM "unheard" WHERE "person" = $1"#,
    ] {
        acloud::db::statement(forgotten)
            .bind(person.to_owned())
            .execute()?;
    }
    Ok(())
}
