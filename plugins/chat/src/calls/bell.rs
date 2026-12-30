use acloud::notifications::{Notification, withdraw};
use acloud::prelude::*;

use super::{RINGING, changed};
use crate::context::Caller;
use crate::tables::{Call, Seat};
use crate::work;

#[data]
pub struct Unanswered {
    pub call: Id,
}

pub fn ring(caller: &Caller, room: &str, call: &Call, people: &[String]) -> Result<()> {
    Notification::new("ringing", call, format!("/call/{room}"))
        .argument("name", &caller.name)
        .send(people)
        .map(drop)
}

pub fn wait(call: &Call) -> Result<()> {
    let at = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + RINGING);
    work::UNANSWERED
        .at(at)
        .key(call.id.to_string())
        .enqueue(&Unanswered { call: call.id })
}

pub fn rest(call: &Call) -> Result<()> {
    let waiting = Seat::query()
        .filter(Seat::CALL.eq(call.id))
        .filter(Seat::STATE.is_in(["rung", "missed"].map(str::to_owned)));
    if waiting.count()? == 0 {
        withdraw(call)?;
    }
    Ok(())
}

pub fn stop(call: &Call) -> Result<()> {
    let people: Vec<(String,)> = acloud::db::statement(
        r#"UPDATE "seat" SET "state" = 'missed' WHERE "call" = $1 AND "state" = 'rung' RETURNING "person""#,
    )
    .bind(call.id)
    .rows()?;
    if people.is_empty() {
        return Ok(());
    }
    withdraw(call)?;
    let people: Vec<String> = people.into_iter().map(|(person,)| person).collect();
    Notification::new("missed", call, format!("/c/{}", call.room))
        .argument("name", &call.name)
        .send(&people)
        .map(drop)
}

pub fn unanswered(wanted: &Unanswered) -> Result<()> {
    let Some(call) = Call::query().filter(Call::ID.eq(wanted.call)).first()? else {
        return Ok(());
    };
    stop(&call)?;
    changed(&call.room, call.id)
}
