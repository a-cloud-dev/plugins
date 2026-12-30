use std::collections::HashSet;

use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use super::access::{self, Access, MANAGES};
use super::log::{self, Fresh};
use super::tables::{Mention, NewMention, NewParting, Parting, Said};
use super::write::message_in;
use super::{seeking, tally};
use crate::context::Caller;

#[data]
#[derive(Clone)]
pub struct Kept {
    pub event: String,
    pub text: String,
    pub file: Option<Blob>,
    #[serde(default)]
    pub node: Option<String>,
}

impl Kept {
    fn of(said: &Said) -> Self {
        Self {
            event: said.event.clone(),
            text: said.text.clone(),
            file: said.file.as_ref().map(|file| file.0.clone()),
            node: said.node.clone(),
        }
    }
}

fn allowed(caller: &Caller, room: &str, event: &str, key: &str) -> Result<(Access, Said)> {
    access::key(key)?;
    let access = access::joined(caller, room)?;
    let said = message_in(room, event)?;
    let is_said = matches!(said.kind.as_str(), "message" | "reaction" | "encrypted");
    if said.position < access.own.since || !is_said {
        return Err(Error::not_found());
    }
    if said.person != access.me && access.own.power < MANAGES {
        return Err(Error::denied());
    }
    Ok((access, said))
}

fn count_answer(said: &Said, by: i32) -> Result<()> {
    let Some(root) = &said.root else {
        return Ok(());
    };
    acloud::db::statement(
        r#"UPDATE "said" SET "replies" = greatest("replies" + $2, 0) WHERE "event" = $1"#,
    )
    .bind(root.clone())
    .bind(by)
    .execute()
    .map(drop)
}

fn wipe(said: &Said) -> Result<()> {
    acloud::db::statement(
        r#"UPDATE "said" SET "text" = '', "file" = NULL, "blob" = NULL, "node" = NULL, "redacted" = true
            WHERE "event" = $1 OR ("about" = $1 AND "kind" IN ('edit', 'change'))"#,
    )
    .bind(said.event.clone())
    .execute()?;
    acloud::db::statement(r#"DELETE FROM "mention" WHERE "event" = $1"#)
        .bind(said.event.clone())
        .execute()?;
    count_answer(said, -1)
}

pub fn let_go(blob: Option<&str>) -> Result<()> {
    let Some(blob) = blob else {
        return Ok(());
    };
    let others = Said::query()
        .filter(Said::BLOB.eq(Some(blob.to_owned())))
        .count()?;
    let parting = Parting::query()
        .filter(Parting::BLOB.eq(Some(blob.to_owned())))
        .count()?;
    if others + parting == 0 {
        blobs::release(blob)?;
    }
    Ok(())
}

fn removal(room: &str, person: &str, event: &str, key: &str) -> Result<Fresh> {
    let is_free = log::known(person, key)?.is_none();
    Ok(Fresh {
        room: room.to_owned(),
        person: person.to_owned(),
        kind: "removal",
        about: Some(event.to_owned()),
        key: is_free.then(|| key.to_owned()),
        ..Fresh::default()
    })
}

pub fn redact(caller: &Caller, room: &str, event: &str, key: &str) -> Result<()> {
    let (access, _) = allowed(caller, room, event, key)?;
    let mut numbers = tally::reserve(room, 1)?;
    let said = message_in(room, event)?;
    if said.redacted {
        return clear(event).map(drop);
    }
    log::append(&mut numbers, &[removal(room, &access.me, event, key)?])?;
    wipe(&said)?;
    seeking::refresh(room, std::slice::from_ref(&said.event))?;
    let_go(said.blob.as_deref())?;
    log::announce(room)
}

pub fn hide(caller: &Caller, room: &str, event: &str, key: &str) -> Result<bool> {
    let (access, _) = allowed(caller, room, event, key)?;
    tally::hold(room)?;
    let said = message_in(room, event)?;
    if said.redacted {
        return Ok(false);
    }
    let edits = Said::query()
        .filter(Said::ABOUT.eq(Some(event.to_owned())))
        .filter(Said::KIND.is_in(["edit", "change"].map(str::to_owned)))
        .all()?;
    let kept = std::iter::once(&said).chain(&edits).map(Kept::of);
    let mentions = Mention::query().filter(Mention::EVENT.eq(event)).all()?;
    Parting::insert(NewParting {
        event: event.to_owned(),
        room: room.to_owned(),
        person: access.me,
        key: key.to_owned(),
        blob: said.blob.clone(),
        kept: Json(kept.collect()),
        mentions: Json(mentions.into_iter().map(|one| one.person).collect()),
    })?;
    wipe(&said)?;
    seeking::refresh(room, &[said.event])?;
    log::announce(room)?;
    Ok(true)
}

fn put_back(said: &Said, parting: Parting) -> Result<()> {
    for one in parting.kept.0 {
        acloud::db::statement(
            r#"UPDATE "said" SET "text" = $2, "file" = $3, "blob" = $4, "node" = $5, "redacted" = false WHERE "event" = $1"#,
        )
        .bind(one.event)
        .bind(one.text)
        .bind(one.file.clone().map(Json))
        .bind(one.file.map(|file| file.id))
        .bind(one.node)
        .execute()?;
    }
    let mentions = parting.mentions.0.into_iter().map(|person| NewMention {
        event: said.event.clone(),
        room: said.room.clone(),
        person,
        position: said.position,
    });
    let mentions: Vec<NewMention> = mentions.collect();
    if !mentions.is_empty() {
        Mention::insert_all(mentions)?;
    }
    count_answer(said, 1)
}

pub fn restore(caller: &Caller, room: &str, event: &str) -> Result<()> {
    let access = access::joined(caller, room)?;
    tally::hold(room)?;
    let parting = Parting::query()
        .filter(Parting::EVENT.eq(event))
        .filter(Parting::ROOM.eq(room))
        .filter(Parting::PERSON.eq(access.me.as_str()))
        .first()?
        .ok_or_else(|| Error::invalid("problem.gone"))?;
    forget(event)?;
    put_back(&message_in(room, event)?, parting)?;
    seeking::refresh(room, &[event.to_owned()])?;
    log::announce(room)
}

fn forget(event: &str) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "parting" WHERE "event" = $1"#)
        .bind(event.to_owned())
        .execute()
        .map(drop)
}

pub fn clear(event: &str) -> Result<Option<String>> {
    let find = || Parting::query().filter(Parting::EVENT.eq(event)).first();
    let Some(found) = find()? else {
        return Ok(None);
    };
    let mut numbers = tally::reserve(&found.room, 1)?;
    let Some(parting) = find()? else {
        return Ok(None);
    };
    forget(event)?;
    let gone = removal(&parting.room, &parting.person, event, &parting.key)?;
    log::append(&mut numbers, &[gone])?;
    let_go(parting.blob.as_deref())?;
    log::announce(&parting.room)?;
    Ok(Some(parting.room))
}

pub fn hidden(room_events: &[String]) -> Result<HashSet<String>> {
    if room_events.is_empty() {
        return Ok(HashSet::new());
    }
    let found = Parting::query()
        .filter(Parting::EVENT.is_in(room_events.iter().cloned()))
        .all()?;
    Ok(found.into_iter().map(|one| one.event).collect())
}
