use acloud::notifications::{Notification, withdraw};
use acloud::prelude::*;
use acloud::sharing::Grantee;

use crate::context::Caller;
use crate::frame::is_direct;
use crate::messenger::Details;
use crate::tables::{Alarm, Channel, NewAlarm, NewUnheard, Placement, Unheard};
use crate::work;

const MOST_PEOPLE: usize = 50;
const ROUNDS: i32 = 10;
const PAUSE_SECONDS: i64 = 120;

#[data]
pub struct Again {
    pub alarm: Id,
}

fn is_chat(details: &Details) -> Result<bool> {
    let room = &details.room;
    Ok(is_direct(&room.kind)
        || Channel::query()
            .filter(Channel::ROOM.eq(room.id.as_str()))
            .first()?
            .is_some_and(|found| found.gathering))
}

pub fn begin(caller: &Caller, details: &Details, event: &str) -> Result<()> {
    if !is_chat(details)? {
        return Ok(());
    }
    let room = details.room.id.as_str();
    let silent: Vec<String> = Placement::query()
        .filter(Placement::ROOM.eq(room))
        .filter(Placement::MUTED.eq(true))
        .all()?
        .into_iter()
        .map(|place| place.person)
        .collect();
    let people: Vec<String> = details
        .members
        .iter()
        .filter(|member| member.membership == "join")
        .filter_map(|member| member.person.clone())
        .filter(|person| *person != caller.id && !silent.contains(person))
        .collect();
    let is_known = Alarm::query()
        .filter(Alarm::EVENT.eq(event))
        .first()?
        .is_some();
    if is_known || people.is_empty() || people.len() > MOST_PEOPLE {
        return Ok(());
    }
    let alarm = Alarm::insert(NewAlarm {
        event: event.to_owned(),
        room: room.to_owned(),
        name: caller.name.clone(),
        rounds: ROUNDS,
    })?;
    let resource = alarm.resource();
    resource.register()?;
    for person in people {
        resource.share(&Grantee::User(person.clone()), &["view"])?;
        Unheard::insert(NewUnheard {
            alarm: alarm.id,
            room: room.to_owned(),
            person,
        })?;
    }
    next(&alarm)
}

fn next(alarm: &Alarm) -> Result<()> {
    let at = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + PAUSE_SECONDS);
    work::ALARM
        .at(at)
        .key(alarm.id.to_string())
        .enqueue(&Again { alarm: alarm.id })
}

pub fn again(id: Id) -> Result<()> {
    let Some(alarm) = Alarm::query().filter(Alarm::ID.eq(id)).first()? else {
        return Ok(());
    };
    let people: Vec<String> = Unheard::query()
        .filter(Unheard::ALARM.eq(id))
        .all()?
        .into_iter()
        .map(|one| one.person)
        .collect();
    if people.is_empty() || alarm.rounds <= 0 {
        return end(&alarm);
    }
    withdraw(&alarm)?;
    let way = format!("/c/{}?at={}", alarm.room, alarm.event);
    Notification::new("urgent", &alarm, way)
        .argument("name", &alarm.name)
        .send(&people)?;
    let alarm = Alarm {
        rounds: alarm.rounds - 1,
        ..alarm
    }
    .update()?;
    next(&alarm)
}

fn end(alarm: &Alarm) -> Result<()> {
    work::ALARM.cancel(&alarm.id.to_string())?;
    withdraw(alarm)?;
    acloud::db::statement(r#"DELETE FROM "unheard" WHERE "alarm" = $1"#)
        .bind(alarm.id)
        .execute()
        .map(drop)
}

pub fn forget(event: &str) -> Result<()> {
    match Alarm::query().filter(Alarm::EVENT.eq(event)).first()? {
        Some(alarm) => end(&alarm),
        None => Ok(()),
    }
}

pub fn heard(person: &str, rooms: &[String]) -> Result<()> {
    acloud::db::statement(
        r#"DELETE FROM "unheard" WHERE "person" = $1
            AND "room" IN (SELECT value FROM jsonb_array_elements_text($2::jsonb))"#,
    )
    .bind(person.to_owned())
    .bind(Json(rooms.to_vec()))
    .execute()
    .map(drop)
}
