use std::collections::HashSet;

use acloud::prelude::*;

use super::{RINGING, SILENT, ago, is_live, running};
use crate::context::Caller;
use crate::frame::RoomLine;
use crate::tables::{Call, Seat};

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
        let line = rooms
            .iter()
            .find(|line| line.id == room && (!line.invited || !line.is_channel()))?;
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
            AND s."person" = ANY(ARRAY(SELECT jsonb_array_elements_text($1::jsonb)))"#,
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
