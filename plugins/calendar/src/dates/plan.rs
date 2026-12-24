use std::collections::BTreeMap;

use acloud::Timestamp;
use acloud::prelude::*;

use super::key;
use crate::api::dates::{Planned, Repeat};
use crate::ical::model::{
    AlertOffset, EventKind, EventStatus, FreeBusyStatus, Frequency, NDay, Participant,
    ParticipantKind, ParticipantRole, ParticipationStatus, Privacy, Weekday,
};
use crate::ical::{self, EventFields, EventPatch, EventView, RecurrenceRule, Scope};
use crate::invitations;
use crate::provider::{self, Batch, Calendar, Key, Role, Stored};
use crate::settings;

const MOST_GUESTS: usize = 200;
const WORKDAYS: [Weekday; 5] = [
    Weekday::Mo,
    Weekday::Tu,
    Weekday::We,
    Weekday::Th,
    Weekday::Fr,
];

type People = BTreeMap<String, Participant>;

fn rule(frequency: Frequency, days: Option<Vec<NDay>>) -> Vec<RecurrenceRule> {
    vec![RecurrenceRule {
        frequency,
        interval: None,
        first_day_of_week: None,
        by_day: days,
        by_month_day: None,
        by_month: None,
        by_year_day: None,
        by_week_no: None,
        by_hour: None,
        by_minute: None,
        by_set_position: None,
        count: None,
        until: None,
    }]
}

fn rules(repeat: &Repeat) -> Vec<RecurrenceRule> {
    let workdays = WORKDAYS.map(|day| NDay {
        day,
        nth_of_period: None,
    });
    match repeat {
        Repeat::Never => Vec::new(),
        Repeat::Daily => rule(Frequency::Daily, None),
        Repeat::Workdays => rule(Frequency::Weekly, Some(workdays.to_vec())),
        Repeat::Weekly => rule(Frequency::Weekly, None),
        Repeat::Monthly => rule(Frequency::Monthly, None),
    }
}

fn person(name: &str, address: &str, role: ParticipantRole) -> (String, Participant) {
    let email = ical::short(address);
    let status = if role == ParticipantRole::Owner {
        ParticipationStatus::Accepted
    } else {
        ParticipationStatus::NeedsAction
    };
    let person = Participant {
        name: name.to_owned(),
        email: email.clone(),
        roles: vec![role],
        participation_status: status,
        kind: ParticipantKind::Individual,
    };
    (email.to_lowercase(), person)
}

fn people(wanted: &[String], before: Option<&People>) -> Result<People> {
    let own = me()?;
    let mut ids: Vec<String> = wanted.iter().filter(|id| **id != own.id).cloned().collect();
    ids.sort_unstable();
    ids.dedup();
    let by_mail: People = before
        .into_iter()
        .flatten()
        .filter(|(address, _)| ical::is_mail(address))
        .map(|(address, one)| (address.clone(), one.clone()))
        .collect();
    if ids.is_empty() && by_mail.is_empty() {
        return Ok(People::new());
    }
    if ids.len() > MOST_GUESTS {
        return Err(Error::invalid("too many guests"));
    }
    let named = acloud::people(&ids)?;
    let sent: Vec<&str> = ids.iter().map(String::as_str).collect();
    let mine = provider::my_addresses()?;
    let mine = mine.first().ok_or_else(Error::not_found)?;
    let name_of = |id: &String| named.iter().find(|one| one.id == *id);
    let guests = provider::addresses(&sent)?.into_iter().zip(&ids);
    let guests = guests.map(|(address, id)| {
        let name = name_of(id).map_or("", |one| one.name.as_str());
        person(name, &address, ParticipantRole::Attendee)
    });
    let mut all: People = by_mail;
    all.extend(guests);
    all.extend([person(&own.name, mine, ParticipantRole::Owner)]);
    for (address, one) in &mut all {
        if let Some(held) = before.and_then(|people| people.get(address)) {
            *one = held.clone();
        }
    }
    Ok(all)
}

fn fields(wanted: &Planned, before: Option<&People>) -> Result<EventFields> {
    let zone = wanted.time_zone.as_str();
    Ok(EventFields {
        title: wanted.title.clone(),
        description: wanted.text.clone(),
        rich_description: None,
        location: wanted.place.clone(),
        start: wanted.start.clone(),
        time_zone: Some(zone.to_owned()),
        end_time_zone: None,
        duration: ical::duration(&wanted.start, &wanted.end, zone)?,
        show_without_time: false,
        status: EventStatus::Confirmed,
        free_busy_status: FreeBusyStatus::Busy,
        privacy: Privacy::Public,
        color: None,
        participants: people(&wanted.guests, before)?,
        links: BTreeMap::new(),
        alerts: Vec::new(),
        kind: EventKind::Event,
        buffer_before: 0,
        buffer_after: 0,
    })
}

pub fn writable() -> Result<Vec<Calendar>> {
    let mut all = provider::calendars()?;
    all.retain(|found| found.role.can_write());
    all.sort_by_key(|found| (found.role != Role::Owner, !found.is_default));
    Ok(all)
}

fn is_mine(view: &EventView) -> Result<bool> {
    let organizer = view
        .fields
        .participants
        .iter()
        .find(|(_, person)| person.roles.contains(&ParticipantRole::Owner));
    let Some((address, _)) = organizer else {
        return Ok(true);
    };
    let mine = provider::my_addresses()?;
    Ok(mine
        .iter()
        .any(|own| ical::short(own).to_lowercase() == *address))
}

fn planned(calendars: &[Calendar], uid: &str) -> Result<Option<(Stored, EventView)>> {
    let keys: Vec<Key> = calendars
        .iter()
        .map(|found| Key::new(&found.id, uid))
        .collect();
    let mut found = None;
    let mut is_of_others = false;
    for object in provider::get(&keys)? {
        let view = ical::view(&object.data, &object.key.calendar)?;
        if is_mine(&view)? {
            found = found.or(Some((object, view)));
        } else {
            is_of_others = true;
        }
    }
    if found.is_none() && is_of_others {
        return Err(Error::denied());
    }
    Ok(found)
}

fn patch(old: &EventFields, new: EventFields) -> EventPatch {
    let changed = |is: bool, text: String| is.then_some(text);
    EventPatch {
        title: changed(old.title != new.title, new.title),
        description: changed(old.description != new.description, new.description),
        location: changed(old.location != new.location, new.location),
        start: changed(old.start != new.start, new.start),
        time_zone: (old.time_zone != new.time_zone).then_some(new.time_zone),
        duration: changed(old.duration != new.duration, new.duration),
        show_without_time: old.show_without_time.then_some(false),
        status: (old.status != new.status).then_some(new.status),
        participants: (old.participants != new.participants).then_some(new.participants),
        ..EventPatch::default()
    }
}

fn told(before: Option<&str>, key: &Key) -> Result<()> {
    let after = provider::one(key.clone())?;
    invitations::tell(before, after.as_ref().map(|object| object.data.as_str()));
    Ok(())
}

fn change(object: &Stored, view: &EventView, wanted: &Planned) -> Result<()> {
    let new = fields(wanted, Some(&view.fields.participants))?;
    let rules = rules(&wanted.repeat);
    let patch = patch(&view.fields, new);
    let is_new_rhythm = rules != view.recurrence_rules;
    if patch == EventPatch::default() && !is_new_rhythm {
        return Ok(());
    }
    let change = ical::Change {
        scope: Scope::All,
        recurrence_id: None,
        patch: &patch,
        rules: is_new_rhythm.then_some(rules.as_slice()),
    };
    let changed = ical::change(&object.data, &change, &view.uid, Timestamp::now())?;
    let data = changed.head.ok_or_else(Error::not_found)?;
    Batch::new().replace(object, data).apply()?;
    told(Some(&object.data), &object.key)
}

pub fn plan(app: &str, wanted: &Planned) -> Result<()> {
    let uid = key::uid(app, &wanted.key)?;
    provider::begin()?;
    let calendars = writable()?;
    if let Some((object, view)) = planned(&calendars, &uid)? {
        return change(&object, &view, wanted);
    }
    let home = calendars
        .first()
        .ok_or_else(|| Error::invalid("there is no calendar to write to"))?;
    let mut fields = fields(wanted, None)?;
    fields.alerts = settings::mine()?
        .reminders_for(&home.id)
        .into_iter()
        .map(|minutes_before| AlertOffset { minutes_before })
        .collect();
    let data = ical::create(&uid, &fields, &rules(&wanted.repeat), Timestamp::now())?;
    Batch::new().add(&home.id, &uid, data).apply()
}

pub fn cancel(app: &str, key: &str) -> Result<bool> {
    let uid = key::uid(app, key)?;
    let Some((object, _)) = planned(&writable()?, &uid)? else {
        return Ok(false);
    };
    Batch::new().remove(&object).apply()?;
    invitations::tell(Some(&object.data), None);
    Ok(true)
}
