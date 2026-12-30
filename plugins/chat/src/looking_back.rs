use acloud::prelude::*;

use crate::context::Caller;
use crate::messenger::{self as chat, Change, Entry, Position};

const STEP: u32 = 100;
const MOST: usize = 50;

#[data]
pub struct Asked {
    room: String,
    before: Option<String>,
}

#[data]
pub struct Named {
    room: String,
    places: Vec<i64>,
}

#[data]
pub struct After {
    room: String,
    after: i64,
}

#[data]
pub struct Sent {
    id: String,
    person: String,
    cursor: u64,
    at: Timestamp,
    sealed: String,
    change: Option<Change>,
}

#[data]
pub struct Step {
    messages: Vec<Sent>,
    before: Option<String>,
}

fn sent(entry: Entry) -> Option<Sent> {
    let sealed = entry.sealed()?.to_owned();
    Some(Sent {
        id: entry.id,
        person: entry.person,
        cursor: entry.cursor,
        at: entry.at,
        change: entry.change,
        sealed,
    })
}

fn part((found, has_more): (Vec<Entry>, bool), edge: impl Fn(&Entry) -> Option<String>) -> Step {
    let before = found.last().filter(|_| has_more).and_then(edge);
    Step {
        messages: found.into_iter().filter_map(sent).collect(),
        before,
    }
}

pub fn step(caller: &Caller, asked: Asked) -> Result<Step> {
    chat::seated(caller, &asked.room)?;
    let position = asked.before.map_or(Position::Newest, Position::Before);
    let line = chat::read(caller, &asked.room, None, &position, STEP)?;
    Ok(Step {
        messages: line.events.into_iter().filter_map(sent).collect(),
        before: line.previous,
    })
}

pub fn changed(caller: &Caller, since: &After) -> Result<Step> {
    chat::seated(caller, &since.room)?;
    let found = chat::changed(caller, &since.room, since.after)?;
    Ok(part(found, |entry| {
        entry
            .change
            .as_ref()
            .map(|change| change.cursor.to_string())
    }))
}

pub fn named(caller: &Caller, named: Named) -> Result<Step> {
    chat::seated(caller, &named.room)?;
    if named.places.len() > MOST {
        return Err(Error::invalid("problem.tooMany"));
    }
    let found = chat::placed(caller, &named.room, named.places)?;
    Ok(part(found, |entry| Some(entry.cursor.to_string())))
}
