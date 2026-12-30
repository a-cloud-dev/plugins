use std::collections::BTreeMap;

use acloud::Timestamp;
use acloud::prelude::*;

use super::edit::Update;
use super::undo::{self, Held, Kept, Step};
use super::{Change, Changes, Status, found, shown};
use crate::calendars;
use crate::ical::model::{Participant, ParticipantRole, ParticipationStatus};
use crate::ical::{self, EventPatch, EventView, Mine};
use crate::invitations;
use crate::provider::{self, Batch, Edit, Shared, Stored};

type People = BTreeMap<String, Participant>;

fn lets_me_change(copy: &Stored) -> Result<bool> {
    if !ical::lets_guests_change(&copy.data)? {
        return Ok(false);
    }
    let all = invitations::mine()?;
    let mine = Mine {
        address: "",
        all: &all,
    };
    let is_invited = ical::invited_as(&copy.data, &mine)?.is_some();
    Ok(is_invited && !ical::is_organized_by(&copy.data, &all)?)
}

pub fn shared_patch(copy: &Stored, wanted: &Update) -> Result<Option<EventPatch>> {
    if !lets_me_change(copy)? {
        return Ok(None);
    }
    let all = wanted.patch.clone();
    let patch = EventPatch {
        title: all.title,
        description: all.description,
        rich_description: all.rich_description,
        location: all.location,
        start: all.start,
        time_zone: all.time_zone,
        end_time_zone: all.end_time_zone,
        duration: all.duration,
        show_without_time: all.show_without_time,
        participants: all.participants,
        links: all.links,
        ..EventPatch::default()
    };
    let is_shared = wanted.recurrence_rules.is_some() || patch != EventPatch::default();
    Ok(is_shared.then_some(patch))
}

fn people_on(view: &EventView, date: Option<&str>) -> People {
    let own = date.and_then(|date| view.recurrence_overrides.get(date));
    let own = own.and_then(|own| own.patch.participants.clone());
    own.unwrap_or_else(|| view.fields.participants.clone())
}

fn is_owner(person: &Participant) -> bool {
    person.roles.contains(&ParticipantRole::Owner)
}

fn as_guest(person: &Participant) -> Participant {
    let is_optional = person.roles.contains(&ParticipantRole::Optional);
    Participant {
        roles: vec![if is_optional {
            ParticipantRole::Optional
        } else {
            ParticipantRole::Attendee
        }],
        participation_status: ParticipationStatus::NeedsAction,
        note: String::new(),
        proposed: None,
        is_here: false,
        ..person.clone()
    }
}

fn joined(theirs: People, copy: &People, wanted: &People, mine: &[String]) -> People {
    let is_me = |key: &str| mine.iter().any(|own| ical::short(own) == key);
    let mut all = theirs;
    all.retain(|key, person| {
        is_owner(person) || is_me(key) || wanted.contains_key(key) || !copy.contains_key(key)
    });
    for (key, person) in wanted {
        match (all.get_mut(key), copy.get(key)) {
            (Some(held), Some(known)) if !is_owner(held) && known.roles != person.roles => {
                held.roles = as_guest(person).roles;
            }
            (None, None) => {
                all.insert(key.clone(), as_guest(person));
            }
            _ => {}
        }
    }
    all
}

fn before(home: &Shared) -> Kept {
    Kept {
        calendar: home.calendar.id.to_string(),
        data: home.data.clone(),
        etag: home.etag.clone(),
    }
}

fn taken_along(from: &str, to: &str, uid: &str) -> Result<Option<Change>> {
    let Some(mine) = found(from, uid)?.filter(|_| from != to) else {
        return Ok(None);
    };
    provider::relocate(&mine, to)?;
    Ok(Some(Change {
        id: format!("{from}/{uid}"),
        after: None,
    }))
}

fn shown_after(calendar: &str, edit: &Edit<'_>) -> Result<Change> {
    let mine = found(calendar, edit.uid)?;
    if edit.after.is_none()
        && let Some(gone) = &mine
    {
        Batch::new().quietly().remove(gone).apply()?;
    }
    let kept = mine.filter(|_| edit.after.is_some());
    Ok(Change {
        id: format!("{calendar}/{}", edit.uid),
        after: kept.as_ref().map(shown).transpose()?,
    })
}

fn settled(from: &str, to: &str, home: &Shared, edits: &[Edit<'_>]) -> Result<Changes> {
    let all = provider::write_shared(home, edits)?;
    let (mut changes, mut steps, mut not_notified) = (Vec::new(), Vec::new(), Vec::new());
    for (edit, left) in edits.iter().zip(all) {
        let old = edit.before.map(|before| before.data.as_str());
        let new = left.as_ref().map(|left| left.data.as_str());
        not_notified.extend(invitations::unreached(old, new)?);
        let place = if left.is_some() { to } else { from };
        changes.extend(taken_along(from, place, edit.uid)?);
        changes.push(shown_after(place, edit)?);
        steps.push(Step {
            uid: edit.uid.to_owned(),
            before: edit.before.map(before),
            after: left.map(|left| Held {
                calendar: place.to_owned(),
                etag: left.etag,
            }),
            by_guest: true,
            left: (from != to).then(|| from.to_owned()),
        });
    }
    not_notified.sort();
    not_notified.dedup();
    let id = undo::record(steps)?;
    Ok(Changes {
        status: Status::Done,
        change_id: Some(id.to_string()),
        changes,
        not_notified,
    })
}

pub fn changed(
    copy: &Stored,
    patch: &EventPatch,
    wanted: &Update,
    tail_uid: &str,
) -> Result<Changes> {
    let home = provider::shared(copy)?;
    let mine = ical::view(&copy.data, &copy.key.calendar)?;
    let theirs = ical::view(&home.data, "")?;
    let date = wanted.recurrence_id.as_deref();
    let participants = patch.participants.as_ref().map(|wanted| {
        let own = invitations::mine()?;
        let known = people_on(&mine, date);
        Ok::<_, Error>(joined(people_on(&theirs, date), &known, wanted, &own))
    });
    let patch = EventPatch {
        participants: participants.transpose()?,
        ..patch.clone()
    };
    let change = ical::Change {
        scope: wanted.scope,
        recurrence_id: date,
        patch: &patch,
        rules: wanted.recurrence_rules.as_deref(),
    };
    let result = ical::change(&home.data, &change, tail_uid, Timestamp::now())?;
    let head = result.head.ok_or_else(Error::not_found)?;
    let first = Edit {
        uid: &copy.key.uid,
        before: Some(&home),
        after: Some(&head),
    };
    let tail = result.tail.as_deref().map(|data| Edit {
        uid: tail_uid,
        before: None,
        after: Some(data),
    });
    let edits: Vec<Edit<'_>> = std::iter::once(first).chain(tail).collect();
    let from = &copy.key.calendar;
    let to = wanted.move_to.as_ref().unwrap_or(from);
    if to != from && !calendars::one(to)?.can_write() {
        return Err(Error::denied());
    }
    settled(from, to, &home, &edits)
}

struct Back {
    uid: String,
    now: Option<(Stored, Shared)>,
    data: Option<String>,
}

fn current(uid: &str, held: &Held) -> Result<(Stored, Shared)> {
    let changed = || Error::conflict("somebody changed the event");
    let copy = found(&held.calendar, uid)?.ok_or_else(changed)?;
    let home = provider::shared(&copy)?;
    if home.etag == held.etag {
        Ok((copy, home))
    } else {
        Err(changed())
    }
}

fn backwards(step: Step) -> Result<Back> {
    let now = step
        .after
        .map(|held| current(&step.uid, &held))
        .transpose()?;
    let last = now.as_ref().map(|(_, home)| home.data.as_str());
    let data = step.before.map(|kept| ical::renewed(&kept.data, last));
    Ok(Back {
        uid: step.uid,
        data: data.transpose()?,
        now,
    })
}

pub fn undone(steps: Vec<Step>) -> Result<Changes> {
    let left = steps.iter().find_map(|step| step.left.clone());
    let all = steps
        .into_iter()
        .map(backwards)
        .collect::<Result<Vec<_>>>()?;
    let first = all.iter().find_map(|back| back.now.as_ref());
    let (copy, home) = first.ok_or_else(Error::not_found)?;
    let edits: Vec<Edit<'_>> = all
        .iter()
        .map(|back| Edit {
            uid: &back.uid,
            before: back.now.as_ref().map(|(_, home)| home),
            after: back.data.as_deref(),
        })
        .collect();
    let from = &copy.key.calendar;
    settled(from, left.as_ref().unwrap_or(from), home, &edits)
}
