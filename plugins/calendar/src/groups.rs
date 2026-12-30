use acloud::ErrorKind;
use acloud::directory::{self, Party};
use acloud::prelude::*;

use crate::people::PartyView;
use crate::{ical, provider};

const AT_ONCE: u32 = 200;
const PRINCIPAL: &str = "principal:principals/groups/";

fn others(group: &str) -> Result<Vec<Party>> {
    let own = me()?.id;
    let mut found = directory::members(group, None, AT_ONCE)?;
    found.retain(|one| one.id != own);
    Ok(found)
}

pub fn offered(groups: Vec<Party>) -> Result<Vec<PartyView>> {
    let mut shown = Vec::new();
    for group in groups {
        match others(&group.id) {
            Ok(people) if people.is_empty() => {}
            Ok(people) => shown.push(PartyView {
                kind: "group".to_owned(),
                address: format!("{PRINCIPAL}{}", group.id),
                count: Some(u32::try_from(people.len())?),
                id: group.id,
                name: group.name,
            }),
            Err(error) if error.kind() == ErrorKind::Denied => {}
            Err(error) => return Err(error),
        }
    }
    Ok(shown)
}

pub fn members(group: &str) -> Result<Vec<PartyView>> {
    let people = others(group)?;
    let ids: Vec<&str> = people.iter().map(|one| one.id.as_str()).collect();
    let addresses = provider::addresses(&ids)?;
    Ok(people
        .iter()
        .zip(addresses)
        .map(|(one, address)| PartyView {
            kind: "user".to_owned(),
            id: one.id.clone(),
            name: one.name.clone(),
            address: ical::short(&address),
            count: None,
        })
        .collect())
}
