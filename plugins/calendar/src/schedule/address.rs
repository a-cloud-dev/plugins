use acloud::directory::{self, Party, PartyKind};
use acloud::prelude::*;
use acloud::sharing::Grantee;

use crate::ical::tree::{Node, Prop};
use crate::{reached, store};

const MARKERS: [&str; 2] = ["/principals/users/", "principal:principals/users/"];
const MAIL: &str = "mailto:";

pub fn key_of(value: &str) -> Option<String> {
    let lower = value.trim().to_lowercase();
    if let Some(email) = lower.strip_prefix(MAIL) {
        return (!email.is_empty()).then(|| lower.clone());
    }
    let (_, rest) = MARKERS.iter().find_map(|marker| lower.split_once(marker))?;
    let account = rest.trim_end_matches('/');
    (!account.is_empty() && !account.contains('/')).then(|| account.to_owned())
}

pub fn address(account: &str) -> String {
    format!("{}{account}", MARKERS[1])
}

pub fn plain(value: &str) -> String {
    let lower = value.trim().to_lowercase();
    let key = key_of(&lower).unwrap_or(lower);
    key.strip_prefix(MAIL).unwrap_or(&key).to_owned()
}

pub fn organizer(node: &Node) -> Option<&Prop> {
    node.get("ORGANIZER")
}

pub fn attendees(node: &Node) -> impl Iterator<Item = &Prop> {
    node.all("ATTENDEE")
}

pub fn is_left_to_the_client(prop: &Prop) -> bool {
    prop.param("SCHEDULE-AGENT")
        .is_some_and(|agent| matches!(agent.to_ascii_uppercase().as_str(), "CLIENT" | "NONE"))
}

type Known = (String, Option<Party>);

fn find_by_mail_app(all: &mut [Known]) -> Result<()> {
    let unknown = all.iter().filter(|(_, party)| party.is_none());
    let unknown: Vec<&str> = unknown
        .filter_map(|(key, _)| key.strip_prefix(MAIL))
        .collect();
    let owners = reached::owners(&unknown)?;
    if owners.is_empty() {
        return Ok(());
    }
    let people: Vec<Grantee> = owners.values().cloned().map(Grantee::User).collect();
    let people = directory::lookup(&people)?;
    for (key, party) in all.iter_mut().filter(|(_, party)| party.is_none()) {
        let owner = key.strip_prefix(MAIL).and_then(|key| owners.get(key));
        let person = owner.and_then(|id| people.iter().find(|one| one.id == *id));
        *party = person.cloned();
    }
    Ok(())
}

#[derive(Default)]
pub struct People(Vec<Known>);

impl People {
    pub fn of(mut keys: Vec<String>) -> Result<Self> {
        keys.sort();
        keys.dedup();
        let asked: Vec<&str> = keys.iter().map(String::as_str).collect();
        let found = directory::by_address(&asked)?;
        let mut all: Vec<_> = keys.into_iter().zip(found).collect();
        find_by_mail_app(&mut all)?;
        Ok(Self(all))
    }

    pub fn named_in(roots: &[Option<&Node>]) -> Result<Self> {
        let events = roots
            .iter()
            .flatten()
            .flat_map(|root| super::read::events(root));
        let keys = events
            .flat_map(|event| attendees(event).chain(organizer(event)))
            .filter_map(|prop| key_of(&prop.value));
        Self::of(keys.collect())
    }

    pub fn find(&self, key: &str) -> Option<&Party> {
        let (_, party) = self.0.iter().find(|(known, _)| known == key)?;
        party.as_ref().filter(|party| party.kind == PartyKind::User)
    }

    pub fn organizer_not_told(&self, root: &Node, guest: &str) -> store::Outcome<Option<String>> {
        let Some((event, boss)) = super::read::head(root)
            .and_then(|event| Some((event, organizer(event)?.value.as_str())))
        else {
            return Ok(None);
        };
        let is_known = attendees(event).any(|prop| self.is(guest, &prop.value));
        let uid = event.text("UID").unwrap_or_default();
        let is_told = is_known && self.is_held_by(boss, &uid)?;
        Ok((!is_told).then(|| plain(boss)))
    }

    pub fn is_held_by(&self, address: &str, uid: &str) -> store::Outcome<bool> {
        let party = key_of(address).and_then(|key| self.find(&key));
        party.map_or(
            Ok(false),
            |party| Ok(store::held(&party.id, uid)?.is_some()),
        )
    }

    pub fn is_same(&self, one: &str, other: &str) -> bool {
        let person = |key: &str| self.find(key).map(|party| &party.id);
        one == other || (person(one).is_some() && person(one) == person(other))
    }

    pub fn is(&self, person: &str, address: &str) -> bool {
        key_of(address)
            .and_then(|key| self.find(&key))
            .is_some_and(|party| party.id == person)
    }
}
