use acloud::db::statement;
use acloud::prelude::*;

use super::keys::{self, Key};
use super::tables::{Found, State, Zone};
use crate::store;

const LEASE: i64 = 600;
const SOON: i64 = 900;
const LATER: i64 = 6 * 3600;
const SILENT: i64 = 1800;
pub const SETTLED: i64 = 3600;

#[data]
pub struct Asked {
    pub domain: String,
    pub host: String,
    pub keys: Vec<Key>,
    pub found: Found,
}

fn after(seconds: i64) -> Timestamp {
    Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + seconds)
}

pub fn topic() -> Subject {
    Subject::new("zones", "all")
}

pub fn all() -> Result<Vec<Zone>> {
    let wanted = store::domains()?;
    let mut known = Zone::query().order_by("id").all()?;
    known.retain(|zone| wanted.contains(&zone.domain));
    Ok(known)
}

pub fn follow() -> Result<()> {
    let wanted = store::domains()?;
    for mut zone in Zone::query().all()? {
        let is_idle = zone.key.is_empty() && zone.stopped_at.is_none();
        if !is_idle && !wanted.contains(&zone.domain) {
            zone.key.clear();
            zone.gone_at = None;
            zone.stopped_at = None;
            zone.since = None;
            zone.seen_at = None;
            zone.due_at = Timestamp::now();
            zone.update()?;
        }
    }
    for domain in wanted {
        statement(
            "INSERT INTO zone (domain, key, found, due_at) VALUES ($1, '', $2, now())
             ON CONFLICT (domain) DO NOTHING",
        )
        .bind(domain)
        .bind(Json(Found::default()))
        .execute()?;
    }
    Ok(())
}

pub fn is_forgotten(zone: &Zone) -> bool {
    Timestamp::now().unix_seconds() - zone.due_at.unix_seconds() > SILENT
}

pub fn ask_again() -> Result<()> {
    statement("UPDATE zone SET due_at = now()").execute()?;
    acloud::live::changed(topic())
}

pub fn next() -> Result<Option<Asked>> {
    follow()?;
    let now = Timestamp::now();
    let Some(mut zone) = all()?.into_iter().find(|zone| zone.due_at <= now) else {
        return Ok(None);
    };
    zone.due_at = after(LEASE);
    let zone = zone.update()?;
    Ok(Some(Asked {
        domain: zone.domain,
        host: store::host()?,
        keys: keys::first()?,
        found: zone.found.0,
    }))
}

fn state_of(found: &Found, key: &str) -> State {
    let state = found.keys.iter().find(|(name, _)| name == key);
    state.map(|(_, state)| *state).unwrap_or_default()
}

fn remembered(found: Found, before: &Found) -> Found {
    let keys = found.keys.into_iter().map(|(name, state)| match state {
        State::Unknown => (name.clone(), state_of(before, &name)),
        _ => (name, state),
    });
    Found {
        keys: keys.collect(),
        ..found
    }
}

pub fn settle(domain: &str, found: Found) -> Result<()> {
    let zone = Zone::query()
        .filter(Zone::DOMAIN.eq(domain.to_owned()))
        .first()?;
    let known = keys::all()?;
    let (Some(mut zone), Some(newest)) = (zone, known.first()) else {
        return Ok(());
    };
    let now = Timestamp::now();
    zone.seen_at = match state_of(&found, &newest.name) {
        State::There => zone.seen_at.or(Some(now)),
        State::Unknown => zone.seen_at,
        _ => None,
    };
    let is_long = |at: Option<Timestamp>| {
        at.is_some_and(|at| now.unix_seconds() - at.unix_seconds() >= SETTLED)
    };
    let is_over = is_long(zone.gone_at);
    let state = state_of(&found, &zone.key);
    let is_bad = matches!(state, State::Missing | State::Other);
    zone.gone_at = match state {
        State::There => None,
        _ if is_bad => zone.gone_at.or(Some(now)),
        _ => zone.gone_at,
    };
    if is_long(zone.seen_at) && zone.key != newest.name {
        zone.key.clone_from(&newest.name);
        zone.since = Some(now);
        zone.gone_at = None;
        zone.stopped_at = None;
    } else if is_over && is_bad && !zone.key.is_empty() {
        acloud::log::warn!("mail of {domain} is no longer signed, its entry is gone or wrong");
        zone.key.clear();
        zone.since = None;
        zone.gone_at = None;
        zone.stopped_at = Some(now);
    }
    let is_whole =
        zone.key == newest.name && [found.spf, found.dmarc, found.host] == [State::There; 3];
    zone.due_at = after(if is_whole { LATER } else { SOON });
    zone.checked_at = Some(now);
    zone.found = Json(remembered(found, &zone.found.0));
    zone.update()?;
    keys::retire()?;
    acloud::live::changed(topic())
}
