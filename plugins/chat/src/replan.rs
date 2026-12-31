use crate::messenger::{self as chat, MembershipChange, Settings};
use acloud::prelude::*;

use crate::context::Caller;
use crate::datebook::{self, Moved, Rework, Span};
use crate::live;
use crate::meetings;
use crate::members;
use crate::shelves::named;
use crate::tables::Meeting;
use crate::teams::TeamPerson;

const MOST_PEOPLE: usize = 100;

#[data]
pub struct Arranged {
    pub title: String,
    pub about: String,
    pub people: Vec<TeamPerson>,
    pub others: Vec<String>,
    pub zone: String,
    pub local_start: String,
    pub local_end: String,
    pub repeat: Option<String>,
    pub all_day: bool,
}

#[data]
pub struct WantedTime {
    pub starts_at: Timestamp,
    pub ends_at: Timestamp,
    pub zone: String,
    pub local_start: String,
    pub local_end: String,
}

#[data]
pub struct WantedChange {
    pub title: Option<String>,
    pub about: Option<String>,
    pub people: Option<Vec<TeamPerson>>,
    pub when: Option<WantedTime>,
    pub repeat: Option<String>,
}

fn standing(caller: &Caller, room: &str) -> Result<(Meeting, datebook::Standing)> {
    let meeting = meetings::planned_by(caller, room)?;
    let now = datebook::meeting(&meeting.uid)?;
    Ok((meeting, now))
}

pub fn arranged(caller: &Caller, room: &str) -> Result<Arranged> {
    let (_, found) = standing(caller, room)?;
    let people = acloud::people(&found.guests)?;
    Ok(Arranged {
        title: found.title,
        about: found.text,
        people: people
            .into_iter()
            .map(|person| TeamPerson {
                id: person.id,
                name: person.name,
            })
            .collect(),
        others: found.others,
        zone: found.zone,
        local_start: found.start,
        local_end: found.end,
        repeat: found.repeat.map(str::to_owned),
        all_day: found.all_day,
    })
}

fn time_of(when: &WantedTime) -> Result<Moved<'_>> {
    if when.ends_at <= when.starts_at {
        return Err(Error::invalid("problem.time"));
    }
    datebook::checked(&Span {
        zone: &when.zone,
        start: &when.local_start,
        end: &when.local_end,
        repeat: "",
    })?;
    Ok(Moved {
        zone: &when.zone,
        start: &when.local_start,
        end: &when.local_end,
    })
}

struct Guests {
    before: Vec<String>,
    chosen: Vec<String>,
    now: Vec<String>,
}

fn guests_of(caller: &Caller, people: Vec<TeamPerson>, before: Vec<String>) -> Result<Guests> {
    if people.len() > MOST_PEOPLE {
        return Err(Error::invalid("problem.state"));
    }
    let ids = people.into_iter().map(|person| person.id);
    let chosen: Vec<String> = ids.filter(|id| *id != caller.id).collect();
    let shown = acloud::people(&before)?;
    let is_shown = |id: &String| shown.iter().any(|person| person.id == *id);
    let unseen = before
        .iter()
        .filter(|id| !chosen.contains(id) && !is_shown(id));
    let now = chosen.iter().chain(unseen).cloned().collect();
    Ok(Guests {
        before,
        chosen,
        now,
    })
}

fn seat(caller: &Caller, room: &str, guests: &Guests) -> Result<()> {
    let inside: Vec<String> = chat::open(caller, room)?
        .members
        .into_iter()
        .map(|member| member.person)
        .collect();
    let new = guests
        .chosen
        .iter()
        .filter(|id| !inside.contains(id))
        .cloned();
    let new: Vec<String> = new.collect();
    if !new.is_empty() {
        members::invite(caller, room, &new, MembershipChange::Add)?;
    }
    let left = guests.before.iter();
    let left: Vec<&String> = left
        .filter(|person| !guests.now.contains(person) && inside.contains(person))
        .collect();
    for person in &left {
        chat::take_out(caller, room, person)?;
        crate::calls::shut_out(room, person)?;
        crate::alarm::heard(person, &[room.to_owned()])?;
        live::inbox_changed(person)?;
    }
    if left.is_empty() {
        return Ok(());
    }
    chat::announce_all(&[room.to_owned()], None)
}

pub fn change(caller: &Caller, room: &str, wanted: WantedChange) -> Result<()> {
    let (meeting, before) = standing(caller, room)?;
    let title = wanted.title.as_deref().map(named).transpose()?;
    let guests = match wanted.people {
        Some(people) => Some(guests_of(caller, people, before.guests)?),
        None => None,
    };
    let rework = Rework {
        title: title.clone(),
        text: wanted.about.map(|about| about.trim().to_owned()),
        when: wanted.when.as_ref().map(time_of).transpose()?,
        repeat: wanted.repeat.as_deref(),
        guests: guests.as_ref().map(|guests| guests.now.clone()),
    };
    datebook::change(&meeting.uid, rework)?;
    if let Some(name) = &title {
        let settings = Settings {
            name: Some(name.clone()),
            ..Settings::default()
        };
        chat::set_room(caller, room, &settings)?;
    }
    if let Some(guests) = &guests {
        seat(caller, room, guests)?;
    }
    let (starts_at, ends_at) = match &wanted.when {
        Some(when) => (Some(when.starts_at), Some(when.ends_at)),
        None => (meeting.starts_at, meeting.ends_at),
    };
    Meeting {
        title: title.unwrap_or_else(|| meeting.title.clone()),
        starts_at,
        ends_at,
        ..meeting
    }
    .update()?;
    live::inbox_changed(&caller.id)?;
    live::room_changed(room)
}
