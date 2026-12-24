pub mod answering;
mod bell;
mod look;
mod stage;

pub use bell::{Unanswered, unanswered};
pub use look::{
    CallLine, CallView, Ringing, busy, history, live_rooms, ringing, ringing_events, view,
};
pub use stage::{Order, Pass, carry_out, hush, is_there as has_sound, pass};

use crate::messenger as chat;
use acloud::prelude::*;
use acloud::sharing::Grantee;

use crate::context::Caller;
use crate::live;
use crate::notices::{self, Told};
use crate::tables::{Call, NewCall, NewSeat, Seat};

const SILENT: i64 = 120;
const RINGING: i64 = 45;
const MOST_RUNG: usize = 20;

fn ago(seconds: i64) -> Timestamp {
    Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() - seconds)
}

fn is_live(call: &Call) -> bool {
    call.ended_at.is_none() && call.touched_at >= ago(SILENT)
}

pub fn running(room: &str) -> Result<Option<Call>> {
    let found = Call::query()
        .filter(Call::ROOM.eq(room))
        .order_by_desc("started_at")
        .first()?;
    Ok(found.filter(is_live))
}

fn sit(call: Id, person: &str, name: &str, joined: bool) -> Result<()> {
    acloud::db::statement(
        r#"INSERT INTO "seat" ("call", "person", "name", "state", "here", "touched_at") VALUES ($1, $2, $3, $4, $5, $6)
            ON CONFLICT ("call", "person") DO UPDATE
            SET "state" = excluded."state", "here" = excluded."here", "touched_at" = excluded."touched_at""#,
    )
    .bind(call)
    .bind(person.to_owned())
    .bind(name.to_owned())
    .bind(if joined { "joined" } else { "rung" }.to_owned())
    .bind(joined)
    .bind(Timestamp::now())
    .execute()
    .map(drop)
}

fn begin(caller: &Caller, room: &str, video: bool) -> Result<Call> {
    let details = chat::open(caller, room)?;
    if !details.can_begin {
        return Err(Error::denied());
    }
    let now = Timestamp::now();
    let call = Call::insert(NewCall {
        room: room.to_owned(),
        video,
        person: caller.id.clone(),
        name: caller.name.clone(),
        title: details.room.name.clone(),
        started_at: now,
        touched_at: now,
        ended_at: None,
    })?;
    let is_direct = details.room.kind == "dm";
    let others: Vec<(String, String)> = details
        .members
        .into_iter()
        .filter(|member| member.is_inside() || (is_direct && member.membership == "invite"))
        .map(|member| (member.person, member.name))
        .filter(|(person, _)| *person != caller.id)
        .collect();
    if others.is_empty() || others.len() > MOST_RUNG {
        return Ok(call);
    }
    ring(caller, room, &call, &others)?;
    Ok(call)
}

fn ring(caller: &Caller, room: &str, call: &Call, others: &[(String, String)]) -> Result<()> {
    let resource = call.resource();
    resource.register()?;
    for (person, _) in others {
        resource.share(&Grantee::User(person.clone()), &["view"])?;
    }
    let people: Vec<String> = others.iter().map(|(person, _)| person.clone()).collect();
    for (person, name) in others {
        Seat::insert(NewSeat {
            call: call.id,
            person: person.clone(),
            name: name.clone(),
            state: "rung".to_owned(),
            here: false,
            touched_at: Timestamp::now(),
        })?;
    }
    notices::tell(
        caller,
        &people,
        &Told {
            kind: "call",
            room,
            event: &format!("call-{}", call.id),
            root: None,
            sign: "",
            words: "",
        },
    )?;
    bell::ring(caller, room, call, &people)
}

fn answered(me: &str, call: Id) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "notice" WHERE "person" = $1 AND "event" = $2"#)
        .bind(me.to_owned())
        .bind(format!("call-{call}"))
        .execute()
        .map(drop)
}

pub fn enter(caller: &Caller, room: &str, video: bool) -> Result<()> {
    chat::open(caller, room)?;
    chat::hold(room)?;
    let call = match running(room)? {
        Some(call) => call,
        None => begin(caller, room, video)?,
    };
    hang_up_elsewhere(caller, call.id)?;
    sit(call.id, &caller.id, &caller.name, true)?;
    answered(&caller.id, call.id)?;
    bell::rest(&call)?;
    touch(call.id)?;
    changed(room, call.id)
}

fn touch(call: Id) -> Result<()> {
    acloud::db::statement(r#"UPDATE "call" SET "touched_at" = $2 WHERE "id" = $1"#)
        .bind(call)
        .bind(Timestamp::now())
        .execute()
        .map(drop)
}

fn changed(room: &str, call: Id) -> Result<()> {
    let seats = Seat::query().filter(Seat::CALL.eq(call)).all()?;
    let people: Vec<String> = seats.into_iter().map(|seat| seat.person).collect();
    live::inboxes_changed(&people)?;
    live::room_changed(room)
}

pub fn stay(caller: &Caller, room: &str) -> Result<bool> {
    let Some(call) = running(room)? else {
        return Ok(false);
    };
    let moved = acloud::db::statement(
        r#"UPDATE "seat" SET "touched_at" = $3 WHERE "call" = $1 AND "person" = $2 AND "here""#,
    )
    .bind(call.id)
    .bind(caller.id.clone())
    .bind(Timestamp::now())
    .execute()?;
    if moved > 0 {
        touch(call.id)?;
    }
    Ok(moved > 0)
}

pub fn leave(caller: &Caller, room: &str) -> Result<()> {
    match running(room)? {
        Some(call) => step_out(call, &caller.id),
        None => Ok(()),
    }
}

fn step_out(call: Call, person: &str) -> Result<()> {
    acloud::db::statement(
        r#"UPDATE "seat" SET "here" = false, "touched_at" = $3 WHERE "call" = $1 AND "person" = $2"#,
    )
    .bind(call.id)
    .bind(person.to_owned())
    .bind(Timestamp::now())
    .execute()?;
    let left = Seat::query()
        .filter(Seat::CALL.eq(call.id))
        .filter(Seat::HERE.eq(true))
        .filter(Seat::TOUCHED_AT.gt(ago(SILENT)))
        .count()?;
    if left == 0 {
        return over(call);
    }
    changed(&call.room, call.id)
}

fn over(call: Call) -> Result<()> {
    let (room, id) = (call.room.clone(), call.id);
    bell::stop(&call)?;
    Call {
        ended_at: Some(Timestamp::now()),
        ..call
    }
    .update()?;
    acloud::db::statement(r#"UPDATE "seat" SET "here" = false WHERE "call" = $1"#)
        .bind(id)
        .execute()?;
    changed(&room, id)
}

fn hang_up_elsewhere(caller: &Caller, now: Id) -> Result<()> {
    let others: Vec<(Id,)> = acloud::db::statement(
        r#"SELECT c."id" FROM "seat" s JOIN "call" c ON c."id" = s."call"
            WHERE s."person" = $1 AND s."here" AND c."ended_at" IS NULL AND c."id" <> $2"#,
    )
    .bind(caller.id.clone())
    .bind(now)
    .rows()?;
    let ids = others.into_iter().map(|(id,)| id);
    for call in Call::query().filter(Call::ID.is_in(ids)).all()? {
        step_out(call, &caller.id)?;
    }
    Ok(())
}

pub fn leads(caller: &Caller, room: &str) -> Result<bool> {
    let details = chat::open(caller, room)?;
    let begun = running(room)?.is_some_and(|call| call.person == caller.id);
    Ok(details.room.kind != "dm" && details.can_send && (details.can_manage || begun))
}

fn led(caller: &Caller, room: &str) -> Result<Option<Call>> {
    if !leads(caller, room)? {
        return Err(Error::denied());
    }
    running(room)
}

pub fn end(caller: &Caller, room: &str) -> Result<()> {
    let Some(call) = led(caller, room)? else {
        return Ok(());
    };
    stage::clear(call.id)?;
    over(call)
}

pub fn dismiss(caller: &Caller, room: &str, person: &str) -> Result<()> {
    led(caller, room)?;
    shut_out(room, person)
}

pub fn shut_out(room: &str, person: &str) -> Result<()> {
    let Some(call) = running(room)? else {
        return Ok(());
    };
    stage::remove(call.id, person)?;
    live::inbox_changed(person)?;
    step_out(call, person)
}

pub fn decline(caller: &Caller, room: &str) -> Result<()> {
    let Some(call) = running(room)? else {
        return Ok(());
    };
    acloud::db::statement(
        r#"UPDATE "seat" SET "state" = 'declined' WHERE "call" = $1 AND "person" = $2 AND "state" = 'rung'"#,
    )
    .bind(call.id)
    .bind(caller.id.clone())
    .execute()?;
    answered(&caller.id, call.id)?;
    bell::rest(&call)?;
    if chat::open(caller, room)?.room.kind == "dm" && !is_here(call.id, &caller.id)? {
        return over(call);
    }
    changed(room, call.id)
}

pub fn is_here(call: Id, person: &str) -> Result<bool> {
    let found = Seat::query()
        .filter(Seat::CALL.eq(call))
        .filter(Seat::PERSON.eq(person))
        .filter(Seat::HERE.eq(true))
        .filter(Seat::TOUCHED_AT.gt(ago(SILENT)));
    Ok(found.count()? > 0)
}
