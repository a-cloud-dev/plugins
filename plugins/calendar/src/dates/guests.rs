use std::collections::{BTreeMap, HashMap};

use acloud::directory::{self, PartyKind};
use acloud::prelude::*;

use crate::ical;
use crate::ical::model::{Participant, ParticipantKind, ParticipantRole, ParticipationStatus};
use crate::provider;

const MOST_GUESTS: usize = 200;
const LOOKED_AT: u32 = 20;

pub type People = BTreeMap<String, Participant>;

fn is_guest(one: &Participant) -> bool {
    !one.roles.contains(&ParticipantRole::Owner)
}

pub fn ids(all: &People) -> Result<HashMap<String, String>> {
    let mut found: Vec<String> = Vec::new();
    for (address, _) in all
        .iter()
        .filter(|(address, one)| is_guest(one) && !ical::is_mail(address))
    {
        let people = directory::find(address, LOOKED_AT)?.into_iter();
        found.extend(
            people
                .filter(|party| party.kind == PartyKind::User)
                .map(|party| party.id),
        );
    }
    found.sort_unstable();
    found.dedup();
    let mut named = HashMap::new();
    for some in found.chunks(MOST_GUESTS) {
        let asked: Vec<&str> = some.iter().map(String::as_str).collect();
        let addresses = provider::addresses(&asked)?.into_iter();
        let addresses = addresses.map(|address| ical::short(&address).to_lowercase());
        named.extend(addresses.zip(some.iter().cloned()));
    }
    named.retain(|address, _| all.get(address).is_some_and(is_guest));
    Ok(named)
}

pub fn others(all: &People) -> Result<People> {
    let known = ids(all)?;
    Ok(all
        .iter()
        .filter(|(address, one)| is_guest(one) && !known.contains_key(*address))
        .map(|(address, one)| (address.clone(), one.clone()))
        .collect())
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
        note: String::new(),
        member_of: Vec::new(),
        invited_alone: false,
        proposed: None,
        is_here: false,
    };
    (email.to_lowercase(), person)
}

pub fn invite(all: &mut People, address: &str, role: ParticipantRole) {
    let (address, one) = person("", address, role);
    all.entry(address).or_insert(one);
}

pub fn people(wanted: &[String], before: Option<&People>) -> Result<People> {
    let own = me()?;
    let mut ids: Vec<String> = wanted.iter().filter(|id| **id != own.id).cloned().collect();
    ids.sort_unstable();
    ids.dedup();
    let kept = before.map(others).transpose()?.unwrap_or_default();
    if ids.is_empty() && kept.is_empty() {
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
    let mut all: People = kept;
    all.extend(guests);
    all.extend([person(&own.name, mine, ParticipantRole::Owner)]);
    for (address, one) in &mut all {
        if let Some(held) = before.and_then(|people| people.get(address)) {
            *one = held.clone();
        }
    }
    Ok(all)
}
