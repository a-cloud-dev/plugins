use acloud::blobs::Blob;
use acloud::prelude::*;

use super::tables::Said;
use super::write::message_in;
use super::{access, log, seeking, tally};
use crate::context::Caller;

fn own(caller: &Caller, room: &str, event: &str) -> Result<Said> {
    let access = access::writing(caller, room)?;
    let said = message_in(room, event)?;
    if said.position < access.own.since || said.redacted {
        return Err(Error::not_found());
    }
    if said.person != access.me {
        return Err(Error::denied());
    }
    Ok(said)
}

pub fn linked_in(caller: &Caller, room: &str, event: &str) -> Result<String> {
    own(caller, room, event)?.node.ok_or_else(Error::not_found)
}

pub fn own_copy(caller: &Caller, room: &str, event: &str, copy: Blob) -> Result<()> {
    tally::hold(room)?;
    linked_in(caller, room, event)?;
    copy.keep()?;
    acloud::db::statement(
        r#"UPDATE "said" SET "file" = $2, "blob" = $3, "node" = NULL WHERE "event" = $1"#,
    )
    .bind(event.to_owned())
    .bind(Json(copy.clone()))
    .bind(copy.id)
    .execute()?;
    seeking::refresh(room, &[event.to_owned()])?;
    log::announce(room)
}
