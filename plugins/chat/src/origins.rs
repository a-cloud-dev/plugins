use std::collections::{HashMap, HashSet};

use acloud::prelude::*;

use crate::context::Caller;
use crate::messenger::{self as chat, Entry};
use crate::tables::Origin;

const MOST: u32 = 500;

#[data]
#[derive(Clone)]
pub struct OriginView {
    pub room: String,
    pub event: String,
    pub thread: Option<String>,
}

pub fn keep(entry: &Entry, to: &[String], sent: &[String]) -> Result<()> {
    for (room, event) in to.iter().zip(sent) {
        acloud::db::statement(
            r#"INSERT INTO "origin" ("event", "room", "from_room", "from_event", "from_thread")
                VALUES ($1, $2, $3, $4, $5) ON CONFLICT ("event") DO NOTHING"#,
        )
        .bind(event.clone())
        .bind(room.clone())
        .bind(entry.room.clone())
        .bind(entry.id.clone())
        .bind(entry.thread.clone())
        .execute()?;
    }
    Ok(())
}

pub fn of_room(caller: &Caller, room: &str) -> Result<HashMap<String, OriginView>> {
    let found = Origin::query()
        .filter(Origin::ROOM.eq(room))
        .order_by_desc("id")
        .page(Page {
            offset: 0,
            limit: MOST,
        })
        .all()?;
    if found.is_empty() {
        return Ok(HashMap::new());
    }
    let mut rooms: Vec<String> = found.iter().map(|one| one.from_room.clone()).collect();
    rooms.sort();
    rooms.dedup();
    let open: HashSet<String> = chat::summaries(caller, &rooms)?
        .into_iter()
        .filter(|room| !room.invited)
        .map(|room| room.id)
        .collect();
    Ok(found
        .into_iter()
        .filter(|one| open.contains(&one.from_room))
        .map(|one| {
            let from = OriginView {
                room: one.from_room,
                event: one.from_event,
                thread: one.from_thread,
            };
            (one.event, from)
        })
        .collect())
}

pub fn forget(event: &str) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "origin" WHERE "event" = $1 OR "from_event" = $1"#)
        .bind(event.to_owned())
        .execute()
        .map(drop)
}
