use acloud::Timestamp;
use acloud::directory::{self, Party, PartyKind};
use acloud::mail;
use acloud::prelude::*;

use crate::invitations;
use crate::provider::{self, Taken};

const FOUND: u32 = 20;
const MOST_PEOPLE: usize = 50;
const MYSELF: &str = "me";

#[acloud::data]
pub struct PartyView {
    pub kind: String,
    pub id: String,
    pub name: String,
    pub address: String,
}

#[acloud::data]
pub struct Me {
    pub id: String,
    pub name: String,
    pub addresses: Vec<String>,
    pub mail: Option<String>,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Interval {
    pub start_ms: i64,
    pub end_ms: i64,
    pub status: String,
}

#[acloud::data]
pub struct Busy {
    pub id: String,
    pub visible: bool,
    pub intervals: Vec<Interval>,
}

pub fn myself() -> Result<Me> {
    let actor = me()?;
    let addresses = provider::my_addresses()?;
    Ok(Me {
        id: actor.id,
        name: actor.name,
        addresses: addresses
            .iter()
            .map(|address| crate::ical::short(address))
            .collect(),
        mail: invitations::sender().map(|own| own.address),
    })
}

fn is_person(party: &Party) -> bool {
    party.kind == PartyKind::User
}

pub fn find(text: &str) -> Result<Vec<PartyView>> {
    let own = me()?.id;
    let found: Vec<Party> = directory::find(text, FOUND)?
        .into_iter()
        .filter(|party| !(is_person(party) && party.id == own))
        .collect();
    let people: Vec<&str> = found
        .iter()
        .filter(|party| is_person(party))
        .map(|party| party.id.as_str())
        .collect();
    let mut addresses = provider::addresses(&people)?.into_iter();
    Ok(found
        .iter()
        .map(|party| PartyView {
            kind: if is_person(party) { "user" } else { "group" }.to_owned(),
            id: party.id.clone(),
            name: party.name.clone(),
            address: if is_person(party) {
                addresses
                    .next()
                    .map(|address| crate::ical::short(&address))
                    .unwrap_or_default()
            } else {
                String::new()
            },
        })
        .collect())
}

fn by_mail(address: String, name: String) -> PartyView {
    PartyView {
        kind: "mail".to_owned(),
        id: address.to_lowercase(),
        name: if name.is_empty() {
            address.clone()
        } else {
            name
        },
        address,
    }
}

pub fn guests(text: &str) -> Result<Vec<PartyView>> {
    let mut found = find(text)?;
    found.retain(|party| party.kind == "user");
    let typed = text.trim();
    let written = crate::ical::is_mail(typed).then(|| by_mail(typed.to_owned(), String::new()));
    let known = mail::recent_people(typed, FOUND).unwrap_or_default();
    let known = known
        .into_iter()
        .filter(|one| crate::ical::is_mail(&one.address))
        .map(|one| by_mail(one.address, one.name));
    for one in known.chain(written) {
        if !found.iter().any(|other| other.id == one.id) {
            found.push(one);
        }
    }
    Ok(found)
}

fn intervals(spans: Vec<Taken>) -> Vec<Interval> {
    spans
        .into_iter()
        .map(|span| Interval {
            start_ms: span.start.unix_seconds() * 1000,
            end_ms: span.end.unix_seconds() * 1000,
            status: if span.tentative { "tentative" } else { "busy" }.to_owned(),
        })
        .collect()
}

pub fn busy(people: &str, from: i64, to: i64) -> Result<Vec<Busy>> {
    let own = me()?.id;
    let wanted: Vec<&str> = people
        .split(',')
        .filter(|id| !id.is_empty())
        .map(|id| if id == MYSELF { own.as_str() } else { id })
        .collect();
    if wanted.is_empty() || wanted.len() > MOST_PEOPLE || from >= to {
        return Err(Error::invalid("ask for up to 50 people and a span of time"));
    }
    let at = Timestamp::from_unix_seconds;
    Ok(provider::free_times(&wanted, at(from), at(to))?
        .into_iter()
        .map(|found| Busy {
            id: if found.person == own {
                MYSELF.to_owned()
            } else {
                found.person
            },
            visible: found.visible,
            intervals: intervals(found.taken),
        })
        .collect())
}
