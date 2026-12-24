use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::sharing::Grantee;

use super::log::Fresh;
use super::tables::Conversation;
use super::write::listeners;
use crate::context::{Caller, shortened};

const LONGEST: usize = 120;
const AT_ONCE: usize = 500;

pub fn hang(talk: &Conversation) -> Result<()> {
    talk.resource()
        .register_shared(&[(Grantee::Everyone, &["view", "share"])])
}

pub fn ring(caller: &Caller, talk: &Conversation, fresh: &Fresh, event: &str) -> Result<()> {
    if talk.kind != "dm" && fresh.mentions.is_empty() {
        return Ok(());
    }
    let people = listeners(talk, fresh)?;
    if people.is_empty() {
        return Ok(());
    }
    let words = match &fresh.file {
        Some(blob) if fresh.text.is_empty() => blob.name.as_str(),
        _ => fresh.text.as_str(),
    };
    let kind = if fresh.mentions.is_empty() {
        "message"
    } else {
        "mention"
    };
    let told = Notification::new(kind, talk, format!("/c/{}?at={event}", talk.room))
        .argument("name", &caller.name)
        .argument("text", shortened(words, LONGEST))
        .key(format!("room-{}", talk.room));
    for some in people.chunks(AT_ONCE) {
        told.send(some)?;
    }
    Ok(())
}
