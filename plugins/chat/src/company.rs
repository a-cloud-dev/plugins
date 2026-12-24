use std::collections::HashMap;

use acloud::prelude::*;

use crate::context::Caller;
use crate::frame::{RoomLine, is_direct, statuses};
use crate::messenger;

#[data]
#[derive(Clone)]
pub struct Companion {
    pub name: String,
    pub presence: String,
}

pub fn fill(caller: &Caller, lines: &mut [RoomLine]) -> Result<()> {
    let wanted: Vec<String> = lines
        .iter()
        .filter(|line| is_direct(&line.kind) || line.kind == "group")
        .map(|line| line.id.clone())
        .collect();
    if wanted.is_empty() {
        return Ok(());
    }
    let others = messenger::others(caller, &wanted)?;
    let mut people: Vec<String> = others.iter().map(|(_, person, _)| person.clone()).collect();
    people.sort();
    people.dedup();
    let known = statuses(&people)?;
    let mut company: HashMap<String, Vec<Companion>> = HashMap::new();
    for (room, person, name) in others {
        let presence = known
            .get(&person)
            .map_or_else(|| "available".to_owned(), |status| status.presence.clone());
        company
            .entry(room)
            .or_default()
            .push(Companion { name, presence });
    }
    for line in lines {
        line.mates = company.remove(&line.id).unwrap_or_default();
    }
    Ok(())
}
