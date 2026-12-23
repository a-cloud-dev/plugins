use std::collections::HashSet;

use crate::messenger as chat;
use acloud::notifications::Notification;
use acloud::prelude::*;
use acloud::sharing::Grantee;

use crate::context::Caller;
use crate::frame::RoomLine;
use crate::live;
use crate::notices::{self, Told};
use crate::tables::{Call, NewCall, NewSeat, Seat};

const SILENT: i64 = 120;
const RINGING: i64 = 45;
const MOST_RUNG: usize = 20;
const MOST_SHOWN: u32 = 100;

#[data]
#[derive(Clone)]
pub struct SeatView {
    pub person: String,
    pub name: String,
    pub state: String,
    pub here: bool,
}

#[data]
#[derive(Clone)]
pub struct CallView {
    pub id: Id,
    pub video: bool,
    pub started_at: Timestamp,
    pub seats: Vec<SeatView>,
}

#[data]
#[derive(Clone)]
pub struct Ringing {
    pub room: String,
    pub title: String,
    pub name: String,
    pub video: bool,
}

#[data]
pub struct CallLine {
    pub id: Id,
    pub room: String,
    pub title: String,
    pub direct: bool,
    pub video: bool,
    pub way: String,
    pub started_at: Timestamp,
    pub seconds: i64,
    pub live: bool,
}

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

pub fn view(room: &str) -> Result<Option<CallView>> {
    let Some(call) = running(room)? else {
        return Ok(None);
    };
    let limit = ago(SILENT);
    let seats = Seat::query()
        .filter(Seat::CALL.eq(call.id))
        .order_by("name")
        .all()?;
    Ok(Some(CallView {
        id: call.id,
        video: call.video,
        started_at: call.started_at,
        seats: seats
            .into_iter()
            .map(|seat| SeatView {
                here: seat.here && seat.touched_at >= limit,
                person: seat.person,
                name: seat.name,
                state: seat.state,
            })
            .collect(),
    }))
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
    let details = chat::open(room)?;
    if !details.can_send {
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
    let others: Vec<(String, String)> = details
        .members
        .into_iter()
        .filter(|member| member.membership == "join")
        .filter_map(|member| Some((member.person?, member.name)))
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
    Notification::new("call", call, format!("/call/{room}"))
        .argument("name", &caller.name)
        .send(&people)
        .map(drop)
}

fn answered(me: &str, call: Id) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "notice" WHERE "person" = $1 AND "event" = $2"#)
        .bind(me.to_owned())
        .bind(format!("call-{call}"))
        .execute()
        .map(drop)
}

pub fn enter(caller: &Caller, room: &str, video: bool) -> Result<()> {
    chat::open(room)?;
    let call = match running(room)? {
        Some(call) => call,
        None => begin(caller, room, video)?,
    };
    sit(call.id, &caller.id, &caller.name, true)?;
    answered(&caller.id, call.id)?;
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
    for seat in Seat::query().filter(Seat::CALL.eq(call)).all()? {
        live::inbox_changed(&seat.person)?;
    }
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
    let Some(call) = running(room)? else {
        return Ok(());
    };
    acloud::db::statement(
        r#"UPDATE "seat" SET "here" = false, "touched_at" = $3 WHERE "call" = $1 AND "person" = $2"#,
    )
    .bind(call.id)
    .bind(caller.id.clone())
    .bind(Timestamp::now())
    .execute()?;
    let left = Seat::query()
        .filter(Seat::CALL.eq(call.id))
        .filter(Seat::HERE.eq(true))
        .filter(Seat::TOUCHED_AT.gt(ago(SILENT)))
        .count()?;
    let id = call.id;
    if left == 0 {
        Call {
            ended_at: Some(Timestamp::now()),
            ..call
        }
        .update()?;
    }
    changed(room, id)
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
    changed(room, call.id)
}

pub fn ringing(me: &str, rooms: &[RoomLine]) -> Result<Option<Ringing>> {
    let found: Vec<(String, String, bool)> = acloud::db::statement(
        r#"SELECT c."room", c."name", c."video" FROM "seat" s JOIN "call" c ON c."id" = s."call"
            WHERE s."person" = $1 AND s."state" = 'rung' AND c."ended_at" IS NULL AND c."started_at" > $2
            ORDER BY c."started_at" DESC LIMIT 5"#,
    )
    .bind(me.to_owned())
    .bind(ago(RINGING))
    .rows()?;
    Ok(found.into_iter().find_map(|(room, name, video)| {
        let line = rooms.iter().find(|line| line.id == room && !line.invited)?;
        Some(Ringing {
            title: line.name.clone(),
            room,
            name,
            video,
        })
    }))
}

pub fn ringing_events(me: &str) -> Result<Vec<String>> {
    let found: Vec<(Id,)> = acloud::db::statement(
        r#"SELECT c."id" FROM "seat" s JOIN "call" c ON c."id" = s."call"
            WHERE s."person" = $1 AND s."state" = 'rung' AND c."ended_at" IS NULL AND c."started_at" > $2 LIMIT 20"#,
    )
    .bind(me.to_owned())
    .bind(ago(RINGING))
    .rows()?;
    Ok(found
        .into_iter()
        .map(|(id,)| format!("call-{id}"))
        .collect())
}

pub fn busy(people: &[String]) -> Result<HashSet<String>> {
    let found: Vec<(String,)> = acloud::db::statement(
        r#"SELECT DISTINCT s."person" FROM "seat" s JOIN "call" c ON c."id" = s."call"
            WHERE s."here" AND s."touched_at" > $2 AND c."ended_at" IS NULL
            AND s."person" IN (SELECT value FROM jsonb_array_elements_text($1::jsonb))"#,
    )
    .bind(Json(people.to_vec()))
    .bind(ago(SILENT))
    .rows()?;
    Ok(found.into_iter().map(|(person,)| person).collect())
}

fn way(call: &Call, seat: &Seat, me: &str) -> &'static str {
    match seat.state.as_str() {
        _ if call.person == me => "out",
        "joined" => "in",
        "declined" => "declined",
        _ if is_live(call) => "in",
        _ => "missed",
    }
}

pub fn history(caller: &Caller, rooms: &[RoomLine]) -> Result<Vec<CallLine>> {
    let seats = Seat::query()
        .filter(Seat::PERSON.eq(caller.id.as_str()))
        .order_by_desc("id")
        .page(Page {
            offset: 0,
            limit: MOST_SHOWN,
        })
        .all()?;
    if seats.is_empty() {
        return Ok(Vec::new());
    }
    let mut calls = Call::query()
        .filter(Call::ID.is_in(seats.iter().map(|seat| seat.call)))
        .all()?;
    calls.sort_by_key(|call| std::cmp::Reverse(call.started_at));
    Ok(calls
        .into_iter()
        .filter_map(|call| {
            let line = rooms.iter().find(|line| line.id == call.room)?;
            let seat = seats.iter().find(|seat| seat.call == call.id)?;
            let over = call.ended_at.unwrap_or(call.touched_at);
            Some(CallLine {
                id: call.id,
                way: way(&call, seat, &caller.id).to_owned(),
                live: is_live(&call),
                seconds: (over.unix_seconds() - call.started_at.unix_seconds()).max(0),
                started_at: call.started_at,
                video: call.video,
                direct: line.kind == "direct",
                title: if line.name.is_empty() {
                    call.title
                } else {
                    line.name.clone()
                },
                room: call.room,
            })
        })
        .collect())
}

pub fn live_rooms(rooms: &[RoomLine]) -> Result<Vec<String>> {
    let found = Call::query()
        .filter(Call::ENDED_AT.is_null())
        .filter(Call::TOUCHED_AT.gt(ago(SILENT)))
        .filter(Call::ROOM.is_in(rooms.iter().map(|room| room.id.clone())))
        .all()?;
    Ok(found.into_iter().map(|call| call.room).collect())
}
