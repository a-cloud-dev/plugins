use std::collections::BTreeMap;

use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;

use super::errands::{Outgoing, dispatch, may_post};
use super::submit::may_send_as;
use super::{head, receive};
use crate::connected;
use crate::jobs::{Leaving, work};
use crate::language::german;
use crate::posting;
use crate::store::tables::{NewParcel, Parcel, Reached};
use crate::store::{self, Arrived, Marks, Placed, Turn};
use crate::wishes;

pub const WAITING: &str = "waiting";
pub const SENT: &str = "sent";
pub const FAILED: &str = "failed";
pub const TOO_MANY: &str = "too many";
pub const UNKNOWN: &str = "unknown";
pub const LEAVING: &str = "leaving";
pub const UNSURE: &str = "unsure";
pub const OFF: &str = "mailboxes are off";
pub const PASSWORD: &str = "password";
pub const NO_WAY: &str = "no way in";
pub const UNREACHED: &str = "unreached";
const MOST_WAITING: i64 = 100;
const FARTHEST: i64 = 366 * 86_400;
const LONGEST_UNDO: u32 = 120;
pub(super) const HEAD: u32 = 256 * 1024;

pub struct Order {
    pub key: String,
    pub answers: Option<i64>,
    pub replaces: Option<i64>,
    pub send_at: Option<Timestamp>,
    pub undo_seconds: u32,
}

fn known(person: &str, key: &str) -> Result<Option<Parcel>> {
    Parcel::query()
        .filter(Parcel::PERSON.eq(person.to_owned()))
        .filter(Parcel::KEY.eq(key.to_owned()))
        .first()
}

fn everyone(arrived: &Arrived) -> Vec<Reached> {
    let envelope = arrived.shape.envelope.as_deref();
    let envelope = envelope.cloned().unwrap_or_default();
    let all = envelope.to.into_iter().chain(envelope.cc);
    let mut addresses: Vec<String> = all
        .chain(envelope.bcc)
        .map(|one| one.address.to_lowercase())
        .collect();
    addresses.sort_unstable();
    addresses.dedup();
    let people = addresses.into_iter().map(|address| Reached {
        address,
        status: WAITING.to_owned(),
        detail: String::new(),
    });
    people.collect()
}

pub fn draft(turn: &Turn, blob: Blob, key: &str, replaces: Option<i64>) -> Result<(i64, Arrived)> {
    let arrived = store::prepare(blob)?;
    let placed = Placed {
        folder: store::of_kind(&turn.person, store::DRAFTS)?.id.into(),
        delivery: Some(key.to_owned()),
        seen: true,
        draft: true,
        ..Placed::default()
    };
    let added = store::add(turn, &arrived, &placed)?;
    let letter = match added {
        Some(added) => Some(added.letter),
        None => store::delivered(&turn.person, key)?,
    };
    if let Some(old) = replaces {
        let old = store::rows(&turn.person, &[old], false)?;
        let old: Vec<i64> = old
            .iter()
            .filter(|one| one.draft)
            .map(|one| one.id)
            .collect();
        if let ([old], Some(new)) = (old.as_slice(), letter) {
            wishes::replaced(&turn.person, placed.folder, (*old, new))?;
        }
        store::remove(turn, &old)?;
    }
    Ok((letter.ok_or_else(Error::not_found)?, arrived))
}

pub fn send(person: &str, sender: &str, blob: Blob, order: &Order) -> Result<Parcel> {
    let turn = Turn::take(person)?;
    if let Some(earlier) = known(person, &order.key)? {
        return Ok(earlier);
    }
    let waiting = Parcel::query()
        .filter(Parcel::PERSON.eq(person.to_owned()))
        .filter(Parcel::STATE.eq(WAITING.to_owned()));
    if waiting.count()? >= MOST_WAITING {
        return Err(Error::invalid("100 messages are waiting to be sent"));
    }
    let now = Timestamp::now().unix_seconds();
    let earliest = now + i64::from(order.undo_seconds.min(LONGEST_UNDO));
    let wished = order.send_at.map_or(now, Timestamp::unix_seconds);
    if wished > now + FARTHEST {
        return Err(Error::invalid("a message waits a year at most"));
    }
    let send_at = Timestamp::from_unix_seconds(wished.max(earliest));
    let key = format!("send:{}", order.key);
    let (letter, arrived) = draft(&turn, blob, &key, order.replaces)?;
    let envelope = arrived.shape.envelope.as_deref();
    let parcel = Parcel::insert(NewParcel {
        person: person.to_owned(),
        key: order.key.clone(),
        letter,
        answers: order.answers,
        sender: sender.to_owned(),
        subject: envelope.map(|one| one.subject.clone()).unwrap_or_default(),
        people: Json(everyone(&arrived)),
        state: WAITING.to_owned(),
        error: String::new(),
        german: german(),
        send_at,
    })?;
    let id = i64::from(parcel.id);
    work::LEAVE.at(send_at).enqueue(&Leaving { parcel: id })?;
    Ok(parcel)
}

pub fn cancel(person: &str, id: i64) -> Result<()> {
    let found = Parcel::query()
        .filter(Parcel::ID.eq(id))
        .filter(Parcel::PERSON.eq(person.to_owned()))
        .first()?;
    found.ok_or_else(Error::not_found)?;
    let gone = statement("DELETE FROM parcel WHERE id = $1 AND state = 'waiting'")
        .bind(id)
        .execute()?;
    match gone {
        0 => Err(Error::conflict("it has been sent")),
        _ => Ok(()),
    }
}

pub fn parcels(person: &str, ids: &[i64]) -> Result<Vec<Parcel>> {
    let wanted: Vec<Id> = ids.iter().copied().map(Id::from).collect();
    Parcel::query()
        .filter(Parcel::PERSON.eq(person.to_owned()))
        .filter(Parcel::ID.is_in(wanted))
        .all()
}

pub fn shared(blob: Blob) -> Result<Blob> {
    let start = blob.read(0, HEAD)?;
    let head = head::read(&start).map_err(|reply| Error::invalid(reply.text))?;
    let Some(cleaned) = head.without("bcc") else {
        return Ok(blob);
    };
    rewritten(&blob, &cleaned, head.size)
}

pub(super) fn rewritten(blob: &Blob, head: &[u8], size: usize) -> Result<Blob> {
    let mut upload = blobs::create("message.eml", "message/rfc822")?;
    upload.write(head)?;
    let mut place = size as u64;
    while place < blob.size {
        let some = blob.read(place, HEAD)?;
        if some.is_empty() {
            break;
        }
        place += some.len() as u64;
        upload.write(&some)?;
    }
    upload.finish()
}

fn due(id: i64) -> Result<Option<Parcel>> {
    let claimed = statement(
        "UPDATE parcel SET state = 'leaving'
         WHERE id = $1 AND state = 'waiting' AND send_at <= now() RETURNING id",
    )
    .bind(id)
    .one::<(i64,)>()?;
    match claimed {
        Some((id,)) => Parcel::query().filter(Parcel::ID.eq(id)).first(),
        None => Ok(None),
    }
}

struct Sorted {
    owners: Vec<String>,
    outside: Vec<String>,
    error: &'static str,
}

fn sorted(parcel: &mut Parcel) -> Result<Sorted> {
    let (mut owners, mut outside) = (Vec::new(), Vec::new());
    let mut is_unknown = false;
    for one in &mut parcel.people.0 {
        let mark = store::parse_address(&one.address);
        let owner = mark.as_ref().map(store::owner).transpose()?.flatten();
        one.status = if owner.is_some() { SENT } else { FAILED }.to_owned();
        let is_here = mark.is_none_or(|mark| {
            owner.is_none() && store::domains().is_ok_and(|all| all.contains(&mark.domain))
        });
        if owner.is_none() && !is_here {
            outside.push(one.address.clone());
        }
        is_unknown |= owner.is_none() && is_here;
        owners.extend(owner);
    }
    owners.sort_unstable();
    owners.dedup();
    let is_too_many = !outside.is_empty() && !may_post(&parcel.person, outside.len())?;
    let error = match (is_too_many, is_unknown) {
        (true, _) => TOO_MANY,
        (false, true) => UNKNOWN,
        (false, false) => "",
    };
    if is_too_many {
        outside.clear();
    }
    for one in &mut parcel.people.0 {
        if outside.contains(&one.address) {
            one.status = WAITING.to_owned();
        }
    }
    Ok(Sorted {
        owners,
        outside,
        error,
    })
}

pub fn leave(id: i64) -> Result<()> {
    let Some(mut parcel) = due(id)? else {
        return Ok(());
    };
    if connected::is_connected(&parcel.person) {
        return posting::begin(&Turn::take(&parcel.person)?, parcel);
    }
    let sorted = sorted(&mut parcel)?;
    let owners = &sorted.owners;
    let mut turns = BTreeMap::from([(parcel.person.clone(), None)]);
    turns.extend(owners.iter().map(|person| (person.clone(), None)));
    for (person, turn) in &mut turns {
        *turn = Some(Turn::take(person)?);
    }
    let held = store::contents(&parcel.person, &[parcel.letter])?;
    let held = held.first().ok_or_else(Error::not_found)?;
    let arrived = store::prepare(shared(blobs::get(&held.blob)?)?)?;
    let turn_of = |person: &str| {
        turns
            .get(person)
            .and_then(Option::as_ref)
            .ok_or_else(Error::not_found)
    };
    let own = turn_of(&parcel.person)?;
    settled(own, &parcel)?;
    for owner in owners {
        receive::deliver(turn_of(owner)?, &arrived, &parcel.sender)?;
    }
    let outgoing = Outgoing {
        person: &parcel.person,
        parcel: Some(id),
        sender: &parcel.sender,
        blob: &arrived.blob,
        is_german: parcel.german,
        is_signed: may_send_as(&parcel.person, &parcel.sender)?,
    };
    dispatch(&outgoing, &sorted.outside)?;
    let failed = parcel.people.0.iter().any(|one| one.status == FAILED);
    let state = if failed { FAILED } else { SENT };
    Parcel {
        state: state.to_owned(),
        error: sorted.error.to_owned(),
        ..parcel
    }
    .update()?;
    Ok(())
}

pub fn settled(turn: &Turn, parcel: &Parcel) -> Result<()> {
    let letters = [parcel.letter];
    let sent = store::of_kind(&turn.person, store::SENT)?.id.into();
    let written = Marks {
        draft: Some(false),
        ..Marks::default()
    };
    store::mark(turn, &store::Chosen::Letters(&letters), &written)?;
    store::move_letters(turn, &letters, sent)?;
    if let Some(parent) = parcel.answers {
        let answered = Marks {
            answered: Some(true),
            ..Marks::default()
        };
        store::mark(turn, &store::Chosen::Letters(&[parent]), &answered)?;
    }
    Ok(())
}

pub fn withdrawn(turn: &Turn, letter: i64) -> Result<()> {
    let sent: i64 = store::of_kind(&turn.person, store::SENT)?.id.into();
    let rows = store::rows(&turn.person, &[letter], false)?;
    if !rows.iter().any(|row| row.folders.contains(&sent)) {
        return Ok(());
    }
    let unsent = Marks {
        draft: Some(true),
        ..Marks::default()
    };
    store::mark(turn, &store::Chosen::Letters(&[letter]), &unsent)?;
    let drafts = store::of_kind(&turn.person, store::DRAFTS)?.id.into();
    store::move_letters(turn, &[letter], drafts)
}

pub fn resume() -> Result<()> {
    let late = statement(
        "SELECT id FROM parcel WHERE state = 'waiting' AND send_at < now() - interval '2 minutes'
         ORDER BY send_at LIMIT 500",
    )
    .rows::<(i64,)>()?;
    for (parcel,) in late {
        work::LEAVE.enqueue(&Leaving { parcel })?;
    }
    Ok(())
}
