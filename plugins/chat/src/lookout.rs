use acloud::prelude::*;

use crate::context::Caller;
use crate::frame::{is_direct, statuses};
use crate::here::AUTOMATIC;
use crate::live;
use crate::messenger as chat;
use crate::tables::Lookout;

#[data]
pub struct Looking {
    pub on: bool,
}

pub fn is_on(person: &str, room: &str) -> Result<bool> {
    Lookout::query()
        .filter(Lookout::PERSON.eq(person))
        .filter(Lookout::ROOM.eq(room))
        .first()
        .map(|found| found.is_some())
}

pub fn set(caller: &Caller, room: &str, on: bool) -> Result<()> {
    let summary = chat::summaries(caller, &[room.to_owned()])?;
    let kind = summary.first().ok_or_else(Error::not_found)?.kind.as_str();
    let others = chat::others(caller, &[room.to_owned()])?;
    let (Some((_, other, _)), true) = (others.first(), is_direct(kind)) else {
        return Err(Error::invalid("problem.state"));
    };
    let wanted = if on {
        r#"INSERT INTO "lookout" ("person", "room", "other") VALUES ($1, $2, $3)
            ON CONFLICT ("person", "room") DO NOTHING"#
    } else {
        r#"DELETE FROM "lookout" WHERE "person" = $1 AND "room" = $2 AND "other" = $3"#
    };
    acloud::db::statement(wanted)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .bind(other.clone())
        .execute()?;
    live::inbox_changed(&caller.id)
}

pub fn seen(caller: &Caller) -> Result<()> {
    let waiting = Lookout::query()
        .filter(Lookout::OTHER.eq(caller.id.as_str()))
        .all()?;
    if waiting.is_empty() {
        return Ok(());
    }
    let known = statuses(std::slice::from_ref(&caller.id))?;
    if known
        .get(&caller.id)
        .is_none_or(|status| status.presence != AUTOMATIC)
    {
        return Ok(());
    }
    for one in &waiting {
        chat::tell_available(&one.room, &caller.name, &one.person)?;
    }
    acloud::db::statement(r#"DELETE FROM "lookout" WHERE "other" = $1"#)
        .bind(caller.id.clone())
        .execute()?;
    let people: Vec<String> = waiting.into_iter().map(|one| one.person).collect();
    live::inboxes_changed(&people)
}

pub fn forget(person: &str) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "lookout" WHERE "person" = $1 OR "other" = $1"#)
        .bind(person.to_owned())
        .execute()
        .map(drop)
}
