use std::collections::HashMap;

use crate::messenger::{self as chat, NewRoom};
use acloud::prelude::*;

use crate::context::Caller;
use crate::datebook::{self, Entry, Span};
use crate::frame::RoomLine;
use crate::live;
use crate::shelves::named;
use crate::tables::{Meeting, NewMeeting, NewWish, Wish};
use crate::teams::TeamPerson;

const LETTERS: &[u8; 20] = b"abcdefghjkmnpqrstvwx";
const DAY: i64 = 86_400;
const DAYS_BEFORE: i64 = 8;
const DAYS_AFTER: i64 = 16;

#[data]
pub struct MeetingLine {
    pub uid: String,
    pub title: String,
    pub place: String,
    pub people: Vec<String>,
    pub start: Timestamp,
    pub end: Timestamp,
    pub all_day: bool,
    pub busy: bool,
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
    let room = chat::create(
        caller,
        &NewRoom {
            name: title.to_owned(),
            people,
            direct: false,
            past: false,
            asks: false,
            key,
        },
    )?;
    if let Some(known) = Meeting::query()
        .filter(Meeting::ROOM.eq(room.as_str()))
        .first()?
    {
        return Ok(known);
    }
    Meeting::insert(NewMeeting {
        code: code(),
        room,
        uid: Uuid::random().to_string(),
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

pub fn plan(caller: &Caller, mut wanted: WantedMeeting) -> Result<Meeting> {
    let title = named(&wanted.title)?;
    if wanted.ends_at <= wanted.starts_at {
        return Err(Error::invalid("problem.time"));
    }
    if wanted.people.len() > 100 {
        return Err(Error::invalid("problem.state"));
    }
    let span = Span {
        zone: &wanted.zone,
        start: &wanted.local_start,
        end: &wanted.local_end,
        repeat: &wanted.repeat,
    };
    datebook::checked(&span)?;
    if datebook::between(wanted.starts_at, wanted.ends_at)?.is_none() {
        return Err(Error::invalid("problem.noCalendar"));
    }
    wanted.people.retain(|person| person.id != caller.id);
    let ids: Vec<String> = wanted.people.iter().map(|one| one.id.clone()).collect();
    let made = opened(caller, &title, ids.clone(), wanted.key)?;
    if made.starts_at.is_some() {
        return Ok(made);
    }
    acloud::db::save()?;
    let entry = Entry {
        key: &made.uid,
        title: &title,
        text: wanted.about.trim(),
        place: &format!("Chat: {}", made.code),
        guests: ids.clone(),
    };
    datebook::plan(entry, &span)?;
    let made = Meeting {
        starts_at: Some(wanted.starts_at),
        ends_at: Some(wanted.ends_at),
        ..made
    }
    .update()?;
    live::inbox_changed(&caller.id)?;
    live::inboxes_changed(&ids)?;
    Ok(made)
}

impl Meeting {
    pub fn is_dated_by(&self, person: &str) -> bool {
        self.starts_at.is_some() && self.person == person
    }
}

pub fn planned_by(caller: &Caller, room: &str) -> Result<Meeting> {
    let meeting = of_room(room)?.ok_or_else(Error::not_found)?;
    if meeting.is_dated_by(&caller.id) {
        Ok(meeting)
    } else {
        Err(Error::denied())
    }
}

pub fn cancel(caller: &Caller, room: &str) -> Result<()> {
    let meeting = planned_by(caller, room)?;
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

pub fn coming(
    caller: &Caller,
    rooms: &[RoomLine],
    from: Timestamp,
) -> Result<Option<Vec<MeetingLine>>> {
    let away = |days: i64| Timestamp::from_unix_seconds(from.unix_seconds() + days * DAY);
    let Some(dated) = datebook::between(away(-DAYS_BEFORE), away(DAYS_AFTER))? else {
        return Ok(None);
    };
    let uids: Vec<String> = dated.iter().filter_map(|one| one.key.clone()).collect();
    let mut known: HashMap<String, Meeting> = HashMap::new();
    if !uids.is_empty() {
        let found = Meeting::query().filter(Meeting::UID.is_in(uids)).all()?;
        known.extend(found.into_iter().map(|one| (one.uid.clone(), one)));
    }
    let lines = dated
        .into_iter()
        .map(|one| {
            let key = one.key.as_ref();
            let meeting = key
                .and_then(|key| known.get(key))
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
                people: one.people,
                start: one.start,
                end: one.end,
                all_day: one.all_day,
                busy: one.busy,
            }
        })
        .collect();
    Ok(Some(lines))
}

pub fn any_planned(rooms: &[RoomLine]) -> Result<bool> {
    let ids = rooms.iter().map(|room| room.id.clone());
    let planned = Meeting::query()
        .filter(Meeting::ROOM.is_in(ids))
        .filter(Meeting::STARTS_AT.is_not_null());
    Ok(planned.first()?.is_some())
}
