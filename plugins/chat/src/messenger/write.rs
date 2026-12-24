use std::collections::BTreeSet;

use acloud::blobs;
use acloud::prelude::*;

use super::access::{self, Access, MANAGES};
use super::log::{self, Fresh};
use super::tables::{Conversation, Membership, Said};
use super::types::{Content, Message};
use super::{bell, names, tally};
use crate::context::Caller;

const MOST_AT_ONCE: usize = 20;
const MOST_BYTES: usize = 32 * 1024;
const MOST_SEALED: usize = 64 * 1024;
const MOST_FILE: u64 = 20 * 1024 * 1024;
const MOST_MENTIONS: usize = 1000;
const LONGEST_SIGN: usize = 64;

fn long_enough(text: &str) -> Result<()> {
    if text.is_empty() {
        return Err(Error::invalid("problem.empty"));
    }
    short_enough(text)
}

fn short_enough(text: &str) -> Result<()> {
    if text.len() > MOST_BYTES {
        return Err(Error::invalid("problem.tooLong"));
    }
    Ok(())
}

fn fresh(me: &str, message: &Message) -> Result<Fresh> {
    let mut made = Fresh {
        room: message.room.clone(),
        person: me.to_owned(),
        kind: "message",
        shown: message.thread.is_none(),
        root: message.thread.clone(),
        quoted: message.reply_to.clone(),
        key: Some(message.key.clone()),
        mentions: message.mentions.clone(),
        ..Fresh::default()
    };
    match &message.content {
        Content::Text(text) => {
            long_enough(text)?;
            made.text.clone_from(text);
        }
        Content::Emote(text) => {
            long_enough(text)?;
            made.text.clone_from(text);
            made.emote = true;
        }
        Content::File { blob, caption } => {
            short_enough(caption)?;
            if blob.size > MOST_FILE {
                return Err(Error::invalid("problem.tooLarge"));
            }
            made.text.clone_from(caption);
            made.file = Some(blob.clone());
        }
        Content::Sealed(content) => {
            if content.len() > MOST_SEALED {
                return Err(Error::invalid("problem.tooLong"));
            }
            made.kind = "encrypted";
            made.text.clone_from(content);
        }
    }
    Ok(made)
}

fn rooms(caller: &Caller, messages: &[Message]) -> Result<Vec<Access>> {
    let rooms: BTreeSet<&str> = messages.iter().map(|one| one.room.as_str()).collect();
    rooms
        .into_iter()
        .map(|room| {
            let access = access::joined(caller, room)?;
            let fits = messages
                .iter()
                .filter(|one| one.room == room)
                .all(|one| access.talk.encrypted == matches!(one.content, Content::Sealed(_)));
            fits.then_some(access)
                .ok_or_else(|| Error::conflict("problem.state"))
        })
        .collect()
}

fn answered(message: &Message) -> Result<()> {
    let Some(root) = &message.thread else {
        return Ok(());
    };
    let moved = acloud::db::statement(
        r#"UPDATE "said" SET "replies" = "replies" + 1
            WHERE "event" = $1 AND "room" = $2 AND "root" IS NULL
                AND "kind" IN ('message', 'encrypted')"#,
    )
    .bind(root.clone())
    .bind(message.room.clone())
    .execute()?;
    if moved == 0 {
        return Err(Error::not_found());
    }
    Ok(())
}

pub fn send(caller: &Caller, messages: &[Message]) -> Result<Vec<String>> {
    if messages.is_empty() || messages.len() > MOST_AT_ONCE {
        return Err(Error::invalid("problem.tooMany"));
    }
    for message in messages {
        access::key(&message.key)?;
        if message.mentions.len() > MOST_MENTIONS {
            return Err(Error::invalid("problem.tooMany"));
        }
    }
    let access = rooms(caller, messages)?;
    let mut numbers = tally::reserve_each(messages.iter().map(|one| one.room.as_str()))?;
    names::keep(caller)?;
    let mut sent = Vec::with_capacity(messages.len());
    for message in messages {
        if let Some(event) = log::known(&caller.id, &message.key)? {
            sent.push(event);
            continue;
        }
        let made = fresh(&caller.id, message)?;
        if let Some(blob) = &made.file {
            blob.keep()?;
        }
        answered(message)?;
        let made = [made];
        let own = numbers
            .get_mut(message.room.as_str())
            .ok_or_else(Error::not_found)?;
        for placed in log::append(own, &made)? {
            let talk = access.iter().find(|one| one.talk.room == message.room);
            if let (Some(one), [made]) = (talk, &made) {
                bell::ring(caller, &one.talk, made, &placed.event)?;
            }
            sent.push(placed.event);
        }
    }
    for one in &access {
        log::announce(&one.talk.room)?;
    }
    Ok(sent)
}

fn message_in(room: &str, event: &str) -> Result<Said> {
    Said::query()
        .filter(Said::EVENT.eq(event))
        .filter(Said::ROOM.eq(room))
        .first()?
        .ok_or_else(Error::not_found)
}

fn seen(access: &Access, said: &Said) -> Result<()> {
    if said.position < access.own.since || said.redacted {
        return Err(Error::not_found());
    }
    Ok(())
}

pub fn edit(caller: &Caller, room: &str, event: &str, text: &str, key: &str) -> Result<()> {
    access::key(key)?;
    long_enough(text)?;
    let access = access::writing(caller, room)?;
    let said = message_in(room, event)?;
    seen(&access, &said)?;
    if said.person != access.me || said.kind != "message" {
        return Err(Error::denied());
    }
    let mut numbers = tally::reserve(room, 1)?;
    if log::known(&access.me, key)?.is_some() {
        return Ok(());
    }
    let change = Fresh {
        room: room.to_owned(),
        person: access.me,
        kind: "edit",
        text: text.to_owned(),
        about: Some(event.to_owned()),
        key: Some(key.to_owned()),
        ..Fresh::default()
    };
    log::append(&mut numbers, &[change])?;
    acloud::db::statement(
        r#"UPDATE "said" SET "text" = $2, "edited" = true WHERE "event" = $1 AND NOT "redacted""#,
    )
    .bind(event.to_owned())
    .bind(text.to_owned())
    .execute()?;
    log::announce(room)
}

pub fn react(caller: &Caller, room: &str, event: &str, sign: &str, key: &str) -> Result<()> {
    access::key(key)?;
    if sign.is_empty() || sign.len() > LONGEST_SIGN {
        return Err(Error::invalid("problem.state"));
    }
    let access = access::joined(caller, room)?;
    let said = message_in(room, event)?;
    seen(&access, &said)?;
    if !matches!(said.kind.as_str(), "message" | "encrypted") {
        return Err(Error::not_found());
    }
    let mut numbers = tally::reserve(room, 1)?;
    let given = Said::query()
        .filter(Said::ABOUT.eq(Some(event.to_owned())))
        .filter(Said::KIND.eq("reaction"))
        .filter(Said::PERSON.eq(access.me.as_str()))
        .filter(Said::TEXT.eq(sign))
        .filter(Said::REDACTED.eq(false))
        .count()?;
    if given > 0 || log::known(&access.me, key)?.is_some() {
        return Ok(());
    }
    let reaction = Fresh {
        room: room.to_owned(),
        person: access.me,
        kind: "reaction",
        text: sign.to_owned(),
        about: Some(event.to_owned()),
        key: Some(key.to_owned()),
        ..Fresh::default()
    };
    log::append(&mut numbers, &[reaction])?;
    log::announce(room)
}

fn wiped(said: &Said) -> Result<()> {
    acloud::db::statement(
        r#"UPDATE "said" SET "text" = '', "file" = NULL, "blob" = NULL, "redacted" = true
            WHERE "event" = $1 OR ("about" = $1 AND "kind" = 'edit')"#,
    )
    .bind(said.event.clone())
    .execute()?;
    acloud::db::statement(r#"DELETE FROM "mention" WHERE "event" = $1"#)
        .bind(said.event.clone())
        .execute()?;
    if let Some(root) = &said.root {
        acloud::db::statement(
            r#"UPDATE "said" SET "replies" = "replies" - 1 WHERE "event" = $1 AND "replies" > 0"#,
        )
        .bind(root.clone())
        .execute()?;
    }
    let Some(blob) = &said.blob else {
        return Ok(());
    };
    let others = Said::query()
        .filter(Said::BLOB.eq(Some(blob.clone())))
        .count()?;
    if others == 0 {
        blobs::release(blob)?;
    }
    Ok(())
}

pub fn redact(caller: &Caller, room: &str, event: &str, key: &str) -> Result<()> {
    access::key(key)?;
    let access = access::joined(caller, room)?;
    let said = message_in(room, event)?;
    if said.position < access.own.since
        || !matches!(said.kind.as_str(), "message" | "reaction" | "encrypted")
    {
        return Err(Error::not_found());
    }
    if said.person != access.me && access.own.power < MANAGES {
        return Err(Error::denied());
    }
    let mut numbers = tally::reserve(room, 1)?;
    if message_in(room, event)?.redacted || log::known(&access.me, key)?.is_some() {
        return Ok(());
    }
    let removal = Fresh {
        room: room.to_owned(),
        person: access.me,
        kind: "removal",
        about: Some(event.to_owned()),
        key: Some(key.to_owned()),
        ..Fresh::default()
    };
    log::append(&mut numbers, &[removal])?;
    wiped(&said)?;
    log::announce(room)
}

pub fn listeners(talk: &Conversation, fresh: &Fresh) -> Result<Vec<String>> {
    let inside = Membership::query()
        .filter(Membership::ROOM.eq(talk.room.as_str()))
        .filter(Membership::STATE.eq("join"));
    let inside = if talk.kind == "dm" {
        inside
    } else {
        inside.filter(Membership::PERSON.is_in(fresh.mentions.iter().cloned()))
    };
    let named = |person: &String| fresh.mentions.contains(person);
    Ok(inside
        .all()?
        .into_iter()
        .filter(|one| one.person != fresh.person)
        .filter(|one| match one.notify.as_str() {
            "everything" => true,
            "mentions" => named(&one.person),
            _ => false,
        })
        .map(|one| one.person)
        .collect())
}
