use acloud::prelude::*;

use super::access::{self, MANAGES};
use super::log::{self, Fresh};
use super::types::Settings;
use super::{settling, tally};
use crate::context::Caller;

const LONGEST_NAME: usize = 200;
const LONGEST_TOPIC: usize = 2000;

pub fn set_room(caller: &Caller, room: &str, wanted: &Settings) -> Result<()> {
    let access = access::changing(caller, room)?;
    if access.own.power < MANAGES {
        return Err(Error::denied());
    }
    let name = wanted.name.as_deref().map(str::trim);
    let topic = wanted.topic.as_deref().map(str::trim);
    if name.is_some_and(|name| name.chars().count() > LONGEST_NAME)
        || topic.is_some_and(|topic| topic.chars().count() > LONGEST_TOPIC)
    {
        return Err(Error::invalid("problem.tooLong"));
    }
    let happened = |kind, text: &str| Fresh {
        room: room.to_owned(),
        person: access.me.clone(),
        kind,
        text: text.to_owned(),
        shown: true,
        ..Fresh::default()
    };
    let named = name.filter(|name| *name != access.talk.name);
    let about = topic.filter(|topic| *topic != access.talk.topic);
    let sealed = wanted.sealed && !access.talk.encrypted;
    let led = wanted.led.filter(|led| *led != access.talk.led);
    if led.is_some() && access.talk.kind == "dm" {
        return Err(Error::invalid("problem.state"));
    }
    let changes: Vec<Fresh> = named
        .map(|name| happened("named", name))
        .into_iter()
        .chain(about.map(|topic| happened("topic", topic)))
        .chain(sealed.then(|| happened("sealed", "")))
        .chain(led.map(|_| Fresh {
            shown: false,
            ..happened("role", "")
        }))
        .collect();
    if changes.is_empty() {
        return Ok(());
    }
    let mut numbers = tally::reserve(room, changes.len())?;
    log::append(&mut numbers, &changes)?;
    acloud::db::statement(
        r#"UPDATE "conversation" SET "name" = coalesce($2, "name"), "topic" = coalesce($3, "topic"),
            "encrypted" = "encrypted" OR $4,
            "led" = coalesce($5, "led")
            WHERE "room" = $1"#,
    )
    .bind(room.to_owned())
    .bind(named.map(str::to_owned))
    .bind(about.map(str::to_owned))
    .bind(sealed)
    .bind(led)
    .execute()?;
    if sealed {
        settling::mark(room, &caller.id, true)?;
    }
    log::announce(room)
}
