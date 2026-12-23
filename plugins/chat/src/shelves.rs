use std::collections::HashMap;

use crate::messenger as chat;
use acloud::prelude::*;

use crate::context::{Caller, shortened};
use crate::frame::{RoomLine, saved_events};
use crate::live;
use crate::messages::{Around, shown};
use crate::search::Hit;
use crate::shelf::own_shelf;
use crate::tables::{Draft, NewShelf, Shelf};

const MOST_SHELVES: i64 = 50;
const MOST_ROOMS: usize = 20;
const PER_ROOM: u32 = 15;

#[data]
pub struct DraftLine {
    pub id: Id,
    pub room: String,
    pub thread: String,
    pub room_name: String,
    pub direct: bool,
    pub words: String,
    pub changed_at: Timestamp,
}

pub fn named(typed: &str) -> Result<String> {
    let name = shortened(typed, 60);
    if name.is_empty() {
        return Err(Error::invalid("problem.name"));
    }
    Ok(name)
}

pub fn add(caller: &Caller, name: &str) -> Result<Id> {
    let known = Shelf::query()
        .filter(Shelf::PERSON.eq(caller.id.as_str()))
        .count()?;
    if known >= MOST_SHELVES {
        return Err(Error::conflict("problem.tooMany"));
    }
    let shelf = Shelf::insert(NewShelf {
        person: caller.id.clone(),
        name: named(name)?,
        position: i32::try_from(known).unwrap_or(i32::MAX),
    })?;
    live::inbox_changed(&caller.id)?;
    Ok(shelf.id)
}

pub fn rename(caller: &Caller, id: Id, name: &str) -> Result<()> {
    let shelf = own_shelf(caller, id)?;
    Shelf {
        name: named(name)?,
        ..shelf
    }
    .update()?;
    live::inbox_changed(&caller.id)
}

pub fn remove(caller: &Caller, id: Id) -> Result<()> {
    own_shelf(caller, id)?;
    acloud::db::statement(r#"UPDATE "placement" SET "shelf" = NULL WHERE "shelf" = $1"#)
        .bind(id)
        .execute()?;
    Shelf::delete(id)?;
    live::inbox_changed(&caller.id)
}

pub fn drafts(caller: &Caller, rooms: &[RoomLine]) -> Result<Vec<DraftLine>> {
    let by_id: HashMap<&str, &RoomLine> =
        rooms.iter().map(|room| (room.id.as_str(), room)).collect();
    let found = Draft::query()
        .filter(Draft::PERSON.eq(caller.id.as_str()))
        .order_by_desc("changed_at")
        .all()?;
    Ok(found
        .into_iter()
        .filter_map(|draft| {
            let room = by_id.get(draft.room.as_str())?;
            Some(DraftLine {
                id: draft.id,
                room_name: room.name.clone(),
                direct: !room.is_channel(),
                words: shortened(&draft.text, 200),
                room: draft.room,
                thread: draft.thread,
                changed_at: draft.changed_at,
            })
        })
        .collect())
}

pub fn unread(caller: &Caller, rooms: &[RoomLine]) -> Result<Vec<Hit>> {
    let around = Around {
        me: caller.id.clone(),
        my_name: caller.name.clone(),
        saved: saved_events(&caller.id, None)?,
        ..Around::default()
    };
    let mut hits = Vec::new();
    let waiting = rooms
        .iter()
        .filter(|room| room.is_unread() && !room.invited && !room.encrypted);
    for room in waiting.take(MOST_ROOMS) {
        let wanted = room.unread.clamp(1, PER_ROOM);
        let line = chat::read(&room.id, None, &chat::Position::Newest, wanted)?;
        let said = line.events.into_iter().filter(chat::Entry::is_message);
        hits.extend(said.map(|entry| Hit {
            message: shown(entry, &around),
            room_name: room.name.clone(),
            direct: !room.is_channel(),
        }));
    }
    Ok(hits)
}
