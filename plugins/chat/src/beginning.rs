use std::collections::BTreeSet;

use acloud::pages::{Answer, show};
use acloud::prelude::*;

use crate::context::Caller;
use crate::frame::{Frame, RoomLine, frame, is_direct};
use crate::linked;
use crate::live::with_inbox;
use crate::media::{self, Carried};
use crate::messages::MessageView;
use crate::messenger as chat;
use crate::people::{self, PersonLine};
use crate::room::{self, Place, RoomHead};

const MOST_PEOPLE: usize = 100;

#[data]
pub struct Met {
    pub room: RoomLine,
    pub head: RoomHead,
    pub messages: Vec<MessageView>,
    pub older: Option<String>,
}

#[acloud::view]
struct People {
    frame: Frame,
    to: Vec<PersonLine>,
    met: Option<Met>,
}

fn chosen(with: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    with.split(',')
        .filter(|person| !person.is_empty() && seen.insert(*person))
        .take(MOST_PEOPLE)
        .map(str::to_owned)
        .collect()
}

fn line_of(caller: &Caller, frame: &Frame, to: &[String]) -> Result<Option<RoomLine>> {
    if to.is_empty() {
        return Ok(None);
    }
    let all: BTreeSet<&String> = to.iter().chain([&caller.id]).collect();
    let is_pair = all.len() <= 2;
    let all: Vec<String> = all.into_iter().cloned().collect();
    let rooms = chat::together(caller, &all)?;
    let fits = |line: &&RoomLine| {
        !line.encrypted
            && if is_pair {
                is_direct(&line.kind)
            } else {
                line.kind == "group"
            }
    };
    let found = rooms.iter().find_map(|room| {
        frame
            .rooms
            .iter()
            .filter(fits)
            .find(|line| line.id == *room)
    });
    Ok(found.cloned())
}

fn meet(caller: &Caller, line: RoomLine) -> Result<(Met, Vec<Carried>)> {
    let mut opened = room::open(caller, &line.id, &Place::default())?;
    linked::fill(opened.messages.iter_mut())?;
    let copies = media::offered(opened.messages.iter().rev(), None)?;
    media::mark_ready(opened.messages.iter_mut(), &copies);
    let met = Met {
        room: line,
        head: opened.head,
        messages: opened.messages,
        older: opened.older,
    };
    Ok((met, copies))
}

pub fn view(caller: &Caller, with: &str) -> Result<Answer> {
    let frame = frame(caller)?;
    let to = chosen(with);
    let line = line_of(caller, &frame, &to)?;
    let (met, copies) = match line {
        Some(line) => meet(caller, line).map(|(met, copies)| (Some(met), copies))?,
        None => (None, Vec::new()),
    };
    let to = people::known(&to)?;
    let answer = show(&People { frame, to, met })?;
    Ok(media::with_files(with_inbox(answer, &caller.id), &copies))
}
