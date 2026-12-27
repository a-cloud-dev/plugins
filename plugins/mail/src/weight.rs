use std::collections::{BTreeMap, BTreeSet, HashMap};

use acloud::prelude::*;

use crate::mailbox::Head;
use crate::people::Me;
use crate::tables::{NewWeight, Weight};

#[data]
#[derive(Clone)]
pub struct Weighed {
    pub address: String,
    pub before: Option<bool>,
}

pub fn set(person: &str, address: &str, important: Option<bool>) -> Result<Weighed> {
    let row = Weight::query()
        .filter(Weight::PERSON.eq(person.to_owned()))
        .filter(Weight::ADDRESS.eq(address.to_owned()))
        .first()?;
    let before = row.as_ref().map(|row| row.important);
    if let Some(row) = row {
        Weight::delete(row.id)?;
    }
    if let Some(important) = important {
        Weight::insert(NewWeight {
            person: person.to_owned(),
            address: address.to_owned(),
            important,
        })?;
    }
    Ok(Weighed {
        address: address.to_owned(),
        before,
    })
}

fn last_senders<'h>(letters: impl Iterator<Item = (&'h str, &'h str)>) -> BTreeSet<String> {
    let last: BTreeMap<&str, &str> = letters.collect();
    last.values().map(|one| one.to_lowercase()).collect()
}

pub fn learn(me: &Me, heads: &[Head], important: bool) -> Result<Vec<Weighed>> {
    let foreign = heads
        .iter()
        .filter(|head| !me.is(&head.address) && !head.draft);
    last_senders(foreign.map(|head| (head.talk.as_str(), head.address.as_str())))
        .iter()
        .map(|address| set(&me.id, address, Some(important)))
        .collect()
}

pub fn all(person: &str) -> Result<HashMap<String, bool>> {
    let rows = Weight::query()
        .filter(Weight::PERSON.eq(person.to_owned()))
        .all()?;
    Ok(rows
        .into_iter()
        .map(|row| (row.address, row.important))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::last_senders;

    #[test]
    fn only_who_wrote_last_in_a_conversation_is_meant() {
        let letters = [
            ("1", "lena@example.com"),
            ("2", "Ben@example.com"),
            ("1", "Mia@example.com"),
        ];
        let found: Vec<String> = last_senders(letters.into_iter()).into_iter().collect();
        assert_eq!(found, ["ben@example.com", "mia@example.com"]);
    }
}
