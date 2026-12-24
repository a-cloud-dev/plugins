use acloud::directory::{self, Party, PartyKind};
use acloud::prelude::*;

use crate::ical::tree::{Node, Prop};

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

#[derive(Default)]
pub struct People(Vec<(String, Option<Party>)>);

impl People {
    pub fn of(mut keys: Vec<String>) -> Result<Self> {
        keys.sort();
        keys.dedup();
        let asked: Vec<&str> = keys.iter().map(String::as_str).collect();
        let found = directory::by_address(&asked)?;
        Ok(Self(keys.into_iter().zip(found).collect()))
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

    pub fn organizer_not_told(&self, root: &Node, guest: &str) -> Option<String> {
        let event = super::read::head(root)?;
        let organizer = &organizer(event)?.value;
        let is_here = key_of(organizer).is_some_and(|key| self.find(&key).is_some());
        let is_known = attendees(event).any(|prop| self.is(guest, &prop.value));
        (!is_here || !is_known).then(|| plain(organizer))
    }

    pub fn is(&self, person: &str, address: &str) -> bool {
        key_of(address)
            .and_then(|key| self.find(&key))
            .is_some_and(|party| party.id == person)
    }
}
