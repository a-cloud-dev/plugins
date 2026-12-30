use acloud::prelude::*;

use super::is_administrator;
use super::keys::{self, Key, OVERLAP};
use super::records::{POLICY, name_of, permitting, value_of};
use super::tables::{State, Zone};
use super::zones::{self, SETTLED};
use crate::office::unsigned::is_waiting;
use crate::store;

#[data]
#[derive(Default)]
pub struct Alarm {
    pub unsigned: Vec<String>,
    pub silent: bool,
    pub waiting: bool,
}

#[data]
#[serde(rename_all = "snake_case")]
pub enum Purpose {
    Key,
    OldKey,
    Senders,
    Policy,
}

#[data]
pub struct RecordRow {
    pub kind: Purpose,
    pub name: String,
    pub value: String,
    pub state: State,
}

#[data]
pub struct ZoneRow {
    pub domain: String,
    pub signed: bool,
    pub stopped: bool,
    pub signed_from: Option<Timestamp>,
    pub old_until: Option<Timestamp>,
    pub checked_at: Option<Timestamp>,
    pub checking: bool,
    pub records: Vec<RecordRow>,
}

#[data]
pub struct SigningView {
    pub host: String,
    pub host_missing: bool,
    pub changing: bool,
    pub zones: Vec<ZoneRow>,
}

fn after(moment: Timestamp, seconds: i64) -> Timestamp {
    Timestamp::from_unix_seconds(moment.unix_seconds() + seconds)
}

fn records(zone: &Zone, known: &[Key], host: &str) -> Vec<RecordRow> {
    let found = &zone.found.0;
    let mut rows: Vec<RecordRow> = known
        .iter()
        .enumerate()
        .map(|(at, key)| {
            let state = found.keys.iter().find(|(name, _)| *name == key.name);
            RecordRow {
                kind: if at == 0 {
                    Purpose::Key
                } else {
                    Purpose::OldKey
                },
                name: name_of(&key.name, &zone.domain),
                value: value_of(key),
                state: state.map(|(_, state)| *state).unwrap_or_default(),
            }
        })
        .collect();
    rows.push(RecordRow {
        kind: Purpose::Senders,
        name: zone.domain.clone(),
        value: match found.spf {
            State::There => found.spf_text.clone(),
            _ => permitting(&found.spf_text, host),
        },
        state: found.spf,
    });
    rows.push(RecordRow {
        kind: Purpose::Policy,
        name: format!("_dmarc.{}", zone.domain),
        value: POLICY.to_owned(),
        state: found.dmarc,
    });
    rows
}

fn row(zone: &Zone, known: &[Key], host: &str) -> ZoneRow {
    let is_newest = known.first().is_some_and(|key| key.name == zone.key);
    let settled = zone.seen_at.filter(|_| !is_newest);
    ZoneRow {
        domain: zone.domain.clone(),
        signed: !zone.key.is_empty(),
        stopped: zone.stopped_at.is_some(),
        signed_from: settled.map(|seen| after(seen, SETTLED)),
        old_until: zone
            .since
            .filter(|_| is_newest && known.len() > 1)
            .map(|since| after(since, OVERLAP)),
        checked_at: zone.checked_at,
        checking: zone.checked_at.is_none() || zone.due_at <= Timestamp::now(),
        records: records(zone, known, host),
    }
}

pub fn view(tab: &str) -> Result<Option<SigningView>> {
    let is_administrator = is_administrator().unwrap_or_else(|error| {
        acloud::log::warn!("nobody could say who is an administrator: {error}");
        false
    });
    if !is_administrator {
        return Ok(None);
    }
    let empty = SigningView {
        host: String::new(),
        host_missing: false,
        changing: false,
        zones: Vec::new(),
    };
    if tab != "domains" || store::domains()?.is_empty() {
        return Ok(Some(empty));
    }
    zones::follow()?;
    let known = keys::first()?;
    let host = store::host()?;
    let all = zones::all()?;
    Ok(Some(SigningView {
        host_missing: all.iter().any(|zone| zone.found.0.host == State::Missing),
        changing: known.len() > 1,
        zones: all.iter().map(|zone| row(zone, &known, &host)).collect(),
        host,
    }))
}

pub fn alarm() -> Result<Alarm> {
    let zones = zones::all()?;
    if zones.len() < store::domains()?.len() {
        zones::follow()?;
    }
    let stopped = zones.iter().filter(|zone| zone.stopped_at.is_some());
    let alarm = Alarm {
        unsigned: stopped.map(|zone| zone.domain.clone()).collect(),
        silent: zones.iter().any(zones::is_forgotten),
        waiting: is_waiting()?,
    };
    let is_quiet = alarm.unsigned.is_empty() && !alarm.silent && !alarm.waiting;
    match is_quiet || is_administrator().unwrap_or(false) {
        true => Ok(alarm),
        false => Ok(Alarm::default()),
    }
}
