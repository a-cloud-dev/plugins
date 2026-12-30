use acloud::Timestamp;
use acloud::directory::{self, Party, PartyKind};
use acloud::prelude::*;
use acloud::{ErrorKind, log};

use crate::guests::invited_before;
use crate::invitations;
use crate::provider::{self, Taken};
use crate::schedule::{Except, People};
use crate::{contacts, groups, ical};

const FOUND: u32 = 20;
const MOST_GUESTS: usize = 30;
const MOST_PEOPLE: usize = 50;
const MYSELF: &str = "me";

#[acloud::data]
pub struct PartyView {
    pub kind: String,
    pub id: String,
    pub name: String,
    pub address: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct Me {
    pub id: String,
    pub name: String,
    pub addresses: Vec<String>,
    pub mail: Option<String>,
    pub is_new: bool,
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
    let addresses = invitations::mine()?;
    Ok(Me {
        id: actor.id,
        name: actor.name,
        addresses: addresses
            .iter()
            .map(|address| ical::short(address))
            .collect(),
        mail: invitations::sender().map(|own| own.address),
        is_new: provider::is_untouched()?,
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
                    .map(|address| ical::short(&address))
                    .unwrap_or_default()
            } else {
                String::new()
            },
            count: None,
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
        count: None,
    }
}

pub fn guests(text: &str) -> Result<Vec<PartyView>> {
    let mut found = find(text)?;
    found.retain(|party| party.kind == "user");
    let groups = directory::find(text, FOUND)?.into_iter();
    found.extend(groups::offered(
        groups.filter(|party| !is_person(party)).collect(),
    )?);
    let typed = text.trim();
    let written = ical::is_mail(typed).then(|| (typed.to_owned(), String::new()));
    let mut others = in_contacts(typed);
    others.extend(invited_before(typed)?);
    others.extend(written);
    for one in known_here(others)? {
        if !found.iter().any(|other| other.id == one.id) {
            found.push(one);
        }
    }
    found.truncate(MOST_GUESTS);
    Ok(found)
}

fn in_contacts(text: &str) -> Vec<(String, String)> {
    if text.is_empty() {
        return Vec::new();
    }
    match contacts::find(text, FOUND) {
        Ok(found) => found
            .into_iter()
            .filter(|one| ical::is_mail(&one.address))
            .map(|one| (one.address, one.name))
            .collect(),
        Err(error) => {
            if error.kind() != ErrorKind::Unavailable {
                log::warn!("contacts gave no guests: {}", error.message());
            }
            Vec::new()
        }
    }
}

fn known_here(found: Vec<(String, String)>) -> Result<Vec<PartyView>> {
    let own = me()?.id;
    let key = |address: &str| format!("mailto:{}", address.to_lowercase());
    let here = People::of(found.iter().map(|(address, _)| key(address)).collect())?;
    let mut shown = Vec::with_capacity(found.len());
    for (address, name) in found {
        match here.find(&key(&address)) {
            Some(party) if party.id == own => {}
            Some(party) => shown.extend(provider::addresses(&[&party.id])?.first().map(
                |address| PartyView {
                    kind: "user".to_owned(),
                    address: ical::short(address),
                    id: party.id.clone(),
                    name: party.name.clone(),
                    count: None,
                },
            )),
            None => shown.push(by_mail(address, name)),
        }
    }
    Ok(shown)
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

fn known(event: &str, start: i64) -> Result<Option<Except>> {
    let Some((calendar, uid)) = event.split_once('/') else {
        return Ok(None);
    };
    let seen = provider::one(provider::Key::new(calendar, uid))?;
    let Some(object) = seen.filter(|object| !object.masked) else {
        return Ok(None);
    };
    Except::of(object.id, &object.data, start).map_err(Error::from)
}

pub fn busy(
    people: &str,
    (from, to): (i64, i64),
    meeting: Option<(&str, i64)>,
) -> Result<Vec<Busy>> {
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
    let except = match meeting {
        Some((event, start)) => known(event, start)?,
        None => None,
    };
    Ok(
        provider::free_times(&wanted, (at(from), at(to)), except.as_ref())?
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
            .collect(),
    )
}
