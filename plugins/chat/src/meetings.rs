use std::collections::HashMap;

use crate::messenger::{self as chat, NewRoom};
use acloud::prelude::*;

use crate::context::Caller;
use crate::datebook::{self, Planned};
use crate::frame::RoomLine;
use crate::live;
use crate::shelves::named;
use crate::tables::{Meeting, NewMeeting, NewWish, Wish};
use crate::teams::TeamPerson;

const LETTERS: &[u8; 20] = b"abcdefghjkmnpqrstvwx";
const DAY: i64 = 86_400;
const DAYS_SHOWN: i64 = 14;

#[data]
pub struct MeetingLine {
    pub uid: String,
    pub title: String,
    pub place: String,
    pub start: Timestamp,
    pub end: Timestamp,
    pub all_day: bool,
    pub room: Option<String>,
    pub code: Option<String>,
    pub mine: bool,
}

#[data]
pub struct WantedMeeting {
    pub title: String,
    pub about: String,
    pub people: Vec<TeamPerson>,
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub zone: String,
    pub local_start: String,
    pub local_end: String,
    pub repeat: String,
    pub origin: String,
    pub key: String,
}

fn code() -> String {
    let mut left = Uuid::random().as_u128();
    let mut made = String::with_capacity(12);
    for at in 0..12 {
        if at == 3 || at == 8 {
            made.push('-');
            continue;
        }
        let index = usize::try_from(left % 20).unwrap_or_default();
        made.push(char::from(LETTERS[index]));
        left /= 20;
    }
    made
}

fn opened(caller: &Caller, title: &str, people: Vec<String>, key: String) -> Result<Meeting> {
    let room = chat::create(&NewRoom {
        name: title.to_owned(),
        people,
        direct: false,
        key,
    })?;
    if let Some(known) = Meeting::query()
        .filter(Meeting::ROOM.eq(room.as_str()))
        .first()?
    {
        return Ok(known);
    }
    Meeting::insert(NewMeeting {
        code: code(),
        room,
        uid: format!("{}@chat", Uuid::random()),
        title: title.to_owned(),
        person: caller.id.clone(),
        starts_at: None,
        ends_at: None,
        created_at: Timestamp::now(),
    })
}

pub fn begin(caller: &Caller, title: &str, key: String) -> Result<Meeting> {
    let made = opened(caller, &named(title)?, Vec::new(), key)?;
    live::inbox_changed(&caller.id)?;
    Ok(made)
}

fn is_origin(origin: &str) -> bool {
    let host = origin
        .strip_prefix("https://")
        .or_else(|| origin.strip_prefix("http://"));
    host.is_some_and(|host| {
        !host.is_empty()
            && host.len() < 254
            && host
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || ".-:[]".contains(letter))
    })
}

pub fn plan(caller: &Caller, mut wanted: WantedMeeting) -> Result<Meeting> {
    let title = named(&wanted.title)?;
    if wanted.ends_at <= wanted.starts_at {
        return Err(Error::invalid("problem.time"));
    }
    if !is_origin(&wanted.origin) || wanted.people.len() > 100 {
        return Err(Error::invalid("problem.state"));
    }
    wanted.people.retain(|person| person.id != caller.id);
    let ids: Vec<String> = wanted.people.iter().map(|one| one.id.clone()).collect();
    let made = opened(caller, &title, ids.clone(), wanted.key)?;
    if made.starts_at.is_some() {
        return Ok(made);
    }
    let guests: Vec<(String, String)> = wanted
        .people
        .into_iter()
        .map(|one| (one.id, one.name))
        .collect();
    datebook::put(&Planned {
        uid: &made.uid,
        title: &title,
        about: wanted.about.trim(),
        address: &format!("{}/apps/chat/join/{}", wanted.origin, made.code),
        zone: &wanted.zone,
        start: &wanted.local_start,
        end: &wanted.local_end,
        repeat: &wanted.repeat,
        organizer: &caller.name,
        people: &guests,
    })?;
    let made = Meeting {
        starts_at: Some(wanted.starts_at),
        ends_at: Some(wanted.ends_at),
        ..made
    }
    .update()?;
    live::inbox_changed(&caller.id)?;
    for person in ids {
        live::inbox_changed(&person)?;
    }
    Ok(made)
}

pub fn cancel(caller: &Caller, room: &str) -> Result<()> {
    let meeting = of_room(room)?.ok_or_else(Error::not_found)?;
    if meeting.person != caller.id {
        return Err(Error::denied());
    }
    datebook::cancel(&meeting.uid)?;
    Meeting {
        starts_at: None,
        ends_at: None,
        ..meeting
    }
    .update()?;
    live::inbox_changed(&caller.id)
}

pub fn of_room(room: &str) -> Result<Option<Meeting>> {
    Meeting::query().filter(Meeting::ROOM.eq(room)).first()
}

pub enum Entrance {
    Open(String),
    Asked(String),
}

pub fn enter(caller: &Caller, rooms: &[RoomLine], typed: &str) -> Result<Entrance> {
    let last = typed.trim().trim_end_matches('/').rsplit('/').next();
    let code = last.unwrap_or_default().to_lowercase();
    let meeting = Meeting::query()
        .filter(Meeting::CODE.eq(code.as_str()))
        .first()?
        .ok_or_else(|| Error::invalid("problem.meetingCode"))?;
    if rooms.iter().any(|room| room.id == meeting.room) {
        return Ok(Entrance::Open(meeting.room));
    }
    let known = Wish::query()
        .filter(Wish::ROOM.eq(meeting.room.as_str()))
        .filter(Wish::PERSON.eq(caller.id.as_str()))
        .count()?;
    if known == 0 {
        Wish::insert(NewWish {
            room: meeting.room.clone(),
            person: caller.id.clone(),
            name: caller.name.clone(),
            created_at: Timestamp::now(),
        })?;
        live::room_changed(&meeting.room)?;
        live::inbox_changed(&meeting.person)?;
    }
    Ok(Entrance::Asked(meeting.title))
}

pub fn coming(caller: &Caller, rooms: &[RoomLine], from: Timestamp) -> Result<Vec<MeetingLine>> {
    let end = Timestamp::from_unix_seconds(from.unix_seconds() + DAYS_SHOWN * DAY);
    let dated = datebook::between(from, end)?;
    let uids: Vec<String> = dated.iter().map(|one| one.uid.clone()).collect();
    let mut known: HashMap<String, Meeting> = HashMap::new();
    if !uids.is_empty() {
        let found = Meeting::query().filter(Meeting::UID.is_in(uids)).all()?;
        known.extend(found.into_iter().map(|one| (one.uid.clone(), one)));
    }
    Ok(dated
        .into_iter()
        .map(|one| {
            let meeting = known
                .get(&one.uid)
                .filter(|meeting| rooms.iter().any(|room| room.id == meeting.room));
            MeetingLine {
                room: meeting.map(|meeting| meeting.room.clone()),
                code: meeting.map(|meeting| meeting.code.clone()),
                mine: meeting.is_some_and(|meeting| meeting.person == caller.id),
                place: if meeting.is_some() {
                    String::new()
                } else {
                    one.place
                },
                uid: one.uid,
                title: one.title,
                start: one.start,
                end: one.end,
                all_day: one.all_day,
            }
        })
        .collect())
}
