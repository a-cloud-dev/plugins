use acloud::prelude::*;
use acloud::{Timestamp, Uuid};
use serde::Deserialize;

use super::commit::{Write, answered, commit, unless_stale};
use super::{Changes, by_guest, one, shown};
use crate::ical::{self, EventFields, EventPatch, RecurrenceRule, Scope};
use crate::ical::{Dates, Proposed, Said, Word};
use crate::invitations::{self, Told};
use crate::provider::{self, Key, Reply as Answer, Stored};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Create {
    pub calendar_id: String,
    pub fields: EventFields,
    pub recurrence_rules: Vec<RecurrenceRule>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    pub calendar_id: String,
    pub uid: String,
    pub scope: Scope,
    pub recurrence_id: Option<String>,
    pub patch: EventPatch,
    pub recurrence_rules: Option<Vec<RecurrenceRule>>,
    pub move_to: Option<String>,
    pub expected_sequence: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Delete {
    pub calendar_id: String,
    pub uid: String,
    pub scope: Scope,
    pub recurrence_id: Option<String>,
    pub expected_sequence: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reply {
    pub calendar_id: String,
    pub uid: String,
    pub status: String,
    #[serde(default)]
    pub note: String,
    pub proposed: Option<Proposed>,
    pub recurrence_id: Option<String>,
    #[serde(default)]
    pub following: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Forward {
    pub calendar_id: String,
    pub uid: String,
    pub guests: Vec<String>,
}

pub fn new_uid() -> String {
    Uuid::random().to_string()
}

fn load(calendar: &str, uid: &str, sequence: i64) -> Result<Stored> {
    let object = one(calendar, uid)?;
    if shown(&object)?.sequence != sequence {
        return Err(Error::conflict("somebody changed the event"));
    }
    Ok(object)
}

pub fn create(wanted: &Create) -> Result<Changes> {
    create_as(new_uid(), wanted)
}

pub fn create_as(uid: String, wanted: &Create) -> Result<Changes> {
    let data = ical::create(
        &uid,
        &wanted.fields,
        &wanted.recurrence_rules,
        Timestamp::now(),
    )?;
    commit(&[Write::Add {
        calendar: wanted.calendar_id.clone(),
        uid,
        data,
    }])
}

fn changed(wanted: &Update) -> Result<Changes> {
    let object = load(&wanted.calendar_id, &wanted.uid, wanted.expected_sequence)?;
    if let Some(patch) = by_guest::shared_patch(&object, wanted)? {
        return by_guest::changed(&object, &patch, wanted, &new_uid());
    }
    let tail_uid = new_uid();
    let change = ical::Change {
        scope: wanted.scope,
        recurrence_id: wanted.recurrence_id.as_deref(),
        patch: &wanted.patch,
        rules: wanted.recurrence_rules.as_deref(),
    };
    let result = ical::change(&object.data, &change, &tail_uid, Timestamp::now())?;
    let head = result.head.ok_or_else(Error::not_found)?;
    let target = wanted
        .move_to
        .clone()
        .filter(|home| *home != wanted.calendar_id);
    let tail = result.tail.map(|data| Write::Add {
        calendar: target.clone().unwrap_or_else(|| wanted.calendar_id.clone()),
        uid: tail_uid,
        data,
    });
    let first = match target {
        Some(calendar) => Write::Relocate {
            object,
            calendar,
            data: head,
        },
        None => Write::Replace { object, data: head },
    };
    commit(&std::iter::once(first).chain(tail).collect::<Vec<_>>())
}

pub fn update(wanted: &Update) -> Result<Changes> {
    unless_stale(changed(wanted))
}

fn removed(wanted: &Delete) -> Result<Changes> {
    let object = load(&wanted.calendar_id, &wanted.uid, wanted.expected_sequence)?;
    let left = ical::remove(
        &object.data,
        wanted.scope,
        wanted.recurrence_id.as_deref(),
        Timestamp::now(),
    )?;
    commit(&[match left {
        Some(data) => Write::Replace { object, data },
        None => Write::Remove { object },
    }])
}

pub fn delete(wanted: &Delete) -> Result<Changes> {
    unless_stale(removed(wanted))
}

pub fn forward(wanted: &Forward) -> Result<()> {
    let guests: Vec<&str> = wanted.guests.iter().map(String::as_str).collect();
    provider::forward(&Key::new(&wanted.calendar_id, &wanted.uid), &guests)
}

pub fn answer(wanted: &Reply) -> Result<Changes> {
    let reply = match wanted.status.as_str() {
        "accepted" => Answer::Accepted,
        "tentative" => Answer::Tentative,
        "declined" => Answer::Declined,
        _ => return Err(Error::invalid("answer accepted, tentative or declined")),
    };
    let object = one(&wanted.calendar_id, &wanted.uid)?;
    let word = Word::new(&wanted.note, wanted.proposed);
    if word.proposed != wanted.proposed {
        return Err(Error::invalid("this time cannot be proposed"));
    }
    let date = wanted.recurrence_id.clone();
    let dates = match date.as_deref() {
        Some(date) if wanted.following => Dates::From(date),
        Some(date) => Dates::One(date),
        None => Dates::All,
    };
    let unreached = provider::respond(&object.key, reply, &word, &dates)?;
    let told = if unreached.is_empty() {
        Told::default()
    } else {
        let said = Said {
            date,
            answer: wanted.status.to_ascii_uppercase(),
            word,
            is_same: false,
        };
        invitations::reply(&object.data, &said)
    };
    answered(object, told)
}
