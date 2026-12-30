use std::collections::BTreeMap;

use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;

use super::post::{FAILED, SENT, WAITING};
use super::returned::{Returned, Undelivered, give_back};
use crate::abroad::{Fate, Load};
use crate::connected;
use crate::gate;
use crate::signing;
use crate::store::tables::{Errand, NewErrand, Parcel};
use crate::store::{self, Turn};

const LEASE: i64 = 3600;
const LIFETIME: i64 = 5 * 86_400;
const MOST_A_DAY: i64 = 2000;
const AT_ONCE: usize = 100;
const TOLD_AT: i32 = 9;
const UNSIGNED: &str = "The mail could not be signed yet";
const PAUSES: [i64; 8] = [300, 900, 1800, 3600, 7200, 14_400, 28_800, 43_200];

pub struct Outgoing<'a> {
    pub person: &'a str,
    pub parcel: Option<i64>,
    pub sender: &'a str,
    pub blob: &'a Blob,
    pub is_german: bool,
    pub is_signed: bool,
}

fn soon(seconds: i64) -> Timestamp {
    Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + seconds)
}

pub fn may_post(person: &str, count: usize) -> Result<bool> {
    let day = Timestamp::now().unix_seconds() / 86_400;
    let (all,) = statement(
        "INSERT INTO posted (person, day, count) VALUES ($1, $2, $3)
         ON CONFLICT (person, day) DO UPDATE SET count = posted.count + excluded.count
         RETURNING count",
    )
    .bind(person.to_owned())
    .bind(day)
    .bind(i64::try_from(count)?)
    .one::<(i64,)>()?
    .ok_or_else(Error::not_found)?;
    Ok(all <= MOST_A_DAY)
}

fn sealed(blob: &Blob) -> Option<String> {
    let made = signing::seal(blob);
    made.inspect_err(|error| acloud::log::warn!("a mail waits for its signature: {error}"))
        .ok()
}

pub fn dispatch(outgoing: &Outgoing<'_>, addresses: &[String]) -> Result<()> {
    if connected::is_connected(outgoing.person) {
        return Err(Error::denied());
    }
    let mut domains: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for address in addresses {
        let mark = store::parse_address(address).ok_or_else(|| Error::invalid(address.clone()))?;
        let (local, _) = address.rsplit_once('@').unwrap_or_default();
        let whole = format!("{local}@{}", mark.domain);
        domains.entry(mark.domain).or_default().push(whole);
    }
    let seal = match outgoing.is_signed && !domains.is_empty() {
        true => sealed(outgoing.blob),
        false => Some(String::new()),
    };
    let own = seal.as_ref().map_or(0, String::len) as u64;
    let size = i64::try_from(outgoing.blob.size + own)?;
    for (domain, people) in domains {
        for some in people.chunks(AT_ONCE) {
            outgoing.blob.keep()?;
            Errand::insert(NewErrand {
                person: outgoing.person.to_owned(),
                parcel: outgoing.parcel,
                sender: outgoing.sender.to_owned(),
                domain: domain.clone(),
                people: Json(some.to_vec()),
                blob: outgoing.blob.id.clone(),
                size,
                attempts: 0,
                next_at: Timestamp::now(),
                until: soon(LIFETIME),
                said: String::new(),
                german: outgoing.is_german,
                seal: seal.clone(),
            })?;
        }
    }
    match addresses.is_empty() {
        true => Ok(()),
        false => gate::call(gate::OUTBOX),
    }
}

fn claim() -> Result<Option<Errand>> {
    let claimed = statement(
        "UPDATE errand SET attempts = attempts + 1, next_at = $1 WHERE id =
           (SELECT id FROM errand WHERE next_at <= now() ORDER BY attempts > 0, next_at LIMIT 1
            FOR UPDATE SKIP LOCKED) RETURNING id",
    )
    .bind(soon(LEASE))
    .one::<(i64,)>()?;
    match claimed {
        Some((id,)) => Errand::query().filter(Errand::ID.eq(id)).first(),
        None => Ok(None),
    }
}

fn ready(errand: Errand) -> Result<Option<Errand>> {
    if errand.seal.is_some() {
        return Ok(Some(errand));
    }
    let blob = blobs::get(&errand.blob);
    if let Some(seal) = blob.ok().as_ref().and_then(sealed) {
        let size = errand.size + i64::try_from(seal.len())?;
        let seal = Some(seal);
        return Errand {
            seal,
            size,
            ..errand
        }
        .update()
        .map(Some);
    }
    let later = Fate::Later(UNSIGNED.to_owned());
    settle(errand.id.into(), &vec![later; errand.people.0.len()])?;
    Ok(None)
}

pub fn next() -> Result<Option<Load>> {
    while let Some(errand) = claim()? {
        if let Some(found) = ready(errand)? {
            return Ok(Some(Load {
                errand: i64::from(found.id),
                sender: found.sender,
                domain: found.domain,
                to: found.people.0,
                size: u64::try_from(found.size).unwrap_or(0),
            }));
        }
    }
    Ok(None)
}

pub fn piece(errand: i64, start: u64, size: u32) -> Result<Vec<u8>> {
    let found = Errand::query().filter(Errand::ID.eq(errand)).first()?;
    let found = found.ok_or_else(Error::not_found)?;
    let seal = found.seal.unwrap_or_default().into_bytes();
    match seal.get(usize::try_from(start)?..) {
        Some(rest) if !rest.is_empty() => Ok(rest.to_vec()),
        _ => blobs::get(&found.blob)?.read(start - seal.len() as u64, size),
    }
}

fn note(parcel: Option<i64>, fates: &[(&String, &Fate)]) -> Result<()> {
    let Some(parcel) = parcel else {
        return Ok(());
    };
    statement("SELECT id FROM parcel WHERE id = $1 FOR UPDATE")
        .bind(parcel)
        .execute()?;
    let found = Parcel::query().filter(Parcel::ID.eq(parcel)).first()?;
    let Some(mut found) = found else {
        return Ok(());
    };
    for one in &mut found.people.0 {
        let fate = fates
            .iter()
            .find(|(address, _)| address.eq_ignore_ascii_case(&one.address));
        let Some((_, fate)) = fate else { continue };
        let (status, detail) = match fate {
            Fate::Taken => (SENT, ""),
            Fate::Later(reason) => (WAITING, reason.as_str()),
            Fate::Never(reason) => (FAILED, reason.as_str()),
        };
        one.status = status.to_owned();
        one.detail = detail.to_owned();
    }
    found.update()?;
    Ok(())
}

fn picked(told: &[(&String, &Fate)], of: impl Fn(&Fate) -> Option<String>) -> Vec<Returned> {
    let found = told.iter().filter_map(|(address, fate)| {
        of(fate).map(|reason| Returned {
            address: (*address).clone(),
            reason,
        })
    });
    found.collect()
}

fn tell_sender(errand: &Errand, people: &[Returned], is_given_up: bool) -> Result<()> {
    if people.is_empty() || errand.sender.is_empty() {
        return Ok(());
    }
    let undelivered = Undelivered {
        person: &errand.person,
        sender: &errand.sender,
        blob: &errand.blob,
        is_german: errand.german,
        is_given_up,
    };
    give_back(&undelivered, people)
}

pub fn settle(id: i64, fates: &[Fate]) -> Result<()> {
    let found = Errand::query().filter(Errand::ID.eq(id)).first()?;
    let Some(errand) = found else {
        return Ok(());
    };
    if fates.len() != errand.people.0.len() {
        return Err(Error::invalid("every receiver has one answer"));
    }
    let is_over = Timestamp::now() >= errand.until;
    let fates: Vec<Fate> = fates
        .iter()
        .map(|fate| match fate {
            Fate::Later(reason) if is_over => Fate::Never(reason.clone()),
            fate => fate.clone(),
        })
        .collect();
    let told: Vec<(&String, &Fate)> = errand.people.0.iter().zip(&fates).collect();
    note(errand.parcel, &told)?;
    let never = |fate: &Fate| match fate {
        Fate::Never(reason) => Some(reason.clone()),
        _ => None,
    };
    let later = |fate: &Fate| match fate {
        Fate::Later(reason) => Some(reason.clone()),
        _ => None,
    };
    let refused = picked(&told, never);
    let later = picked(&told, later);
    tell_sender(&errand, &refused, true)?;
    if errand.attempts == TOLD_AT {
        tell_sender(&errand, &later, false)?;
    }
    let Some(said) = later.first().map(|one| one.reason.clone()) else {
        Turn::take(&errand.person)?;
        Errand::delete(errand.id)?;
        return store::release(&errand.blob);
    };
    let turn = usize::try_from(errand.attempts.max(1) - 1)?;
    let pause = PAUSES[turn.min(PAUSES.len() - 1)];
    Errand {
        people: Json(later.into_iter().map(|one| one.address).collect()),
        next_at: soon(pause),
        said,
        ..errand
    }
    .update()?;
    Ok(())
}

pub fn forget(person: &str) -> Result<()> {
    let gone = statement("DELETE FROM errand WHERE person = $1 RETURNING blob")
        .bind(person.to_owned())
        .rows::<(String,)>()?;
    for (blob,) in gone {
        store::release(&blob)?;
    }
    statement("DELETE FROM posted WHERE person = $1")
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}
