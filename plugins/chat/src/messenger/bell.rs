use std::time::Duration;

use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::sharing::Grantee;

use super::access;
use super::log::Fresh;
use super::tables::{Conversation, Mention, Said};
use super::write::listeners;
use crate::context::shortened;
use crate::work;

const LONGEST: usize = 120;
const AT_ONCE: usize = 500;
const PATIENCE: Duration = Duration::from_secs(2);

pub fn hang(talk: &Conversation) -> Result<()> {
    talk.resource()
        .register_shared(&[(Grantee::Everyone, &["view", "share"])])
}

#[data]
pub struct Rung {
    pub event: String,
}

pub fn soon(talk: &Conversation, fresh: &Fresh, event: &str) -> Result<()> {
    if talk.kind != "dm" && fresh.mentions.is_empty() {
        return Ok(());
    }
    work::RING
        .at(Timestamp::now().plus(PATIENCE))
        .enqueue(&Rung {
            event: event.to_owned(),
        })
}

pub fn tell_available(room: &str, name: &str, person: &str) -> Result<()> {
    let talk = access::talk(room)?;
    Notification::new("available", &talk, format!("/c/{room}"))
        .argument("name", name)
        .key(format!("available-{room}"))
        .send(&[person.to_owned()])
        .map(drop)
}

pub fn ring(event: &str) -> Result<()> {
    let Some(said) = Said::query().filter(Said::EVENT.eq(event)).first()? else {
        return Ok(());
    };
    if said.redacted {
        return Ok(());
    }
    let talk = access::talk(&said.room)?;
    let mentions: Vec<String> = Mention::query()
        .filter(Mention::EVENT.eq(event))
        .all()?
        .into_iter()
        .map(|one| one.person)
        .collect();
    let people = listeners(&talk, &said, &mentions)?;
    if people.is_empty() {
        return Ok(());
    }
    let name =
        access::membership(&said.room, &said.person)?.map_or_else(String::new, |one| one.name);
    let told = |kind| {
        Notification::new(kind, &talk, format!("/c/{}?at={event}", talk.room))
            .argument("name", &name)
            .key(format!("room-{}", talk.room))
    };
    let told = if said.kind == "encrypted" {
        told("sealed")
    } else {
        let words = match &said.file {
            Some(blob) if said.text.is_empty() => blob.0.name.as_str(),
            _ => said.text.as_str(),
        };
        let kind = match (mentions.is_empty(), &said.node) {
            (true, Some(_)) if words.is_empty() => "file",
            (true, _) => "message",
            _ => "mention",
        };
        let told = told(kind);
        match kind {
            "file" => told,
            _ => told.argument("text", shortened(words, LONGEST)),
        }
    };
    for some in people.chunks(AT_ONCE) {
        told.send(some)?;
    }
    Ok(())
}
