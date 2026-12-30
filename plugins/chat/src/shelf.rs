use crate::messenger as chat;
use acloud::notifications::withdraw;
use acloud::prelude::*;

use crate::context::{Caller, shortened};
use crate::live;
use crate::tables::{NewSaved, Placement, Saved, Shelf};
use crate::work;

#[data]
pub struct SavedLine {
    pub id: Id,
    pub room: String,
    pub event: String,
    pub room_name: String,
    pub words: String,
    pub by: String,
    pub remind_at: Option<Timestamp>,
    pub due: bool,
    pub said_at: Option<Timestamp>,
}

#[data]
pub struct WantedReminder {
    pub text: String,
    pub at: Timestamp,
    pub key: String,
}

#[data]
pub struct Due {
    pub saved: Id,
}

pub fn own(caller: &Caller, id: Id) -> Result<Saved> {
    let saved = Saved::get(id)?;
    if saved.person != caller.id {
        return Err(Error::not_found());
    }
    Ok(saved)
}

fn keep(caller: &Caller, row: NewSaved) -> Result<Saved> {
    let saved = Saved::insert(row)?;
    chat::hang(caller, &saved.resource(), &[])?;
    Ok(saved)
}

pub fn save(caller: &Caller, room: &str, event: &str, on: bool) -> Result<()> {
    let found = Saved::query()
        .filter(Saved::PERSON.eq(caller.id.as_str()))
        .filter(Saved::EVENT.eq(event))
        .first()?;
    match (found, on) {
        (Some(saved), false) => forget(caller, saved)?,
        (Some(saved), true) => {
            Saved {
                state: "open".to_owned(),
                ..saved
            }
            .update()?;
        }
        (None, true) => drop(fresh(caller, room, event)?),
        (None, false) => {}
    }
    live::inbox_changed(&caller.id)?;
    live::room_changed(room)
}

fn fresh(caller: &Caller, room: &str, event: &str) -> Result<Saved> {
    let entry = chat::events(caller, &[event.to_owned()])?
        .into_iter()
        .find(|entry| entry.room == room && !entry.redacted)
        .ok_or_else(Error::not_found)?;
    let row = NewSaved {
        person: caller.id.clone(),
        room: room.to_owned(),
        event: event.to_owned(),
        words: shortened(entry.text(), 200),
        state: "open".to_owned(),
        remind_at: None,
        created_at: Timestamp::now(),
    };
    keep(caller, row)
}

fn forget(caller: &Caller, saved: Saved) -> Result<()> {
    work::REMIND.cancel(&saved.id.to_string())?;
    withdraw(&saved)?;
    chat::take_down(caller, &saved.resource())?;
    Saved::delete(saved.id)
}

pub fn drop_saved(caller: &Caller, id: Id) -> Result<()> {
    let saved = own(caller, id)?;
    let room = saved.room.clone();
    forget(caller, saved)?;
    live::inbox_changed(&caller.id)?;
    if room.is_empty() {
        return Ok(());
    }
    live::room_changed(&room)
}

pub fn move_to(caller: &Caller, id: Id, state: &str) -> Result<()> {
    if !matches!(state, "open" | "archived" | "done") {
        return Err(Error::invalid("problem.state"));
    }
    let saved = own(caller, id)?;
    if state != "open" {
        work::REMIND.cancel(&saved.id.to_string())?;
        withdraw(&saved)?;
    }
    Saved {
        state: state.to_owned(),
        remind_at: saved.remind_at.filter(|_| state == "open"),
        ..saved
    }
    .update()?;
    live::inbox_changed(&caller.id)
}

fn plan(saved: Saved, at: Timestamp) -> Result<()> {
    if at < Timestamp::now() {
        return Err(Error::invalid("problem.past"));
    }
    withdraw(&saved)?;
    let saved = Saved {
        state: "open".to_owned(),
        remind_at: Some(at),
        ..saved
    }
    .update()?;
    work::REMIND
        .at(at)
        .key(saved.id.to_string())
        .enqueue(&Due { saved: saved.id })
}

pub fn remind_message(caller: &Caller, room: &str, event: &str, at: Timestamp) -> Result<()> {
    let found = Saved::query()
        .filter(Saved::PERSON.eq(caller.id.as_str()))
        .filter(Saved::EVENT.eq(event))
        .first()?;
    let saved = match found {
        Some(saved) => saved,
        None => fresh(caller, room, event)?,
    };
    plan(saved, at)?;
    live::inbox_changed(&caller.id)?;
    live::room_changed(room)
}

pub fn remind_again(caller: &Caller, id: Id, at: Timestamp) -> Result<()> {
    plan(own(caller, id)?, at)?;
    live::inbox_changed(&caller.id)
}

pub fn remind(caller: &Caller, wanted: &WantedReminder) -> Result<()> {
    let words = shortened(&wanted.text, 200);
    if words.is_empty() {
        return Err(Error::invalid("problem.empty"));
    }
    let event = format!("note:{}", wanted.key);
    let known = Saved::query()
        .filter(Saved::PERSON.eq(caller.id.as_str()))
        .filter(Saved::EVENT.eq(event.as_str()))
        .count()?;
    if known > 0 {
        return Ok(());
    }
    let row = NewSaved {
        person: caller.id.clone(),
        room: String::new(),
        event,
        words,
        state: "open".to_owned(),
        remind_at: None,
        created_at: Timestamp::now(),
    };
    let saved = keep(caller, row)?;
    plan(saved, wanted.at)?;
    live::inbox_changed(&caller.id)
}

pub fn lines(
    caller: &Caller,
    state: &str,
    rooms: &[crate::frame::RoomLine],
) -> Result<Vec<SavedLine>> {
    let found = Saved::query()
        .filter(Saved::PERSON.eq(caller.id.as_str()))
        .filter(Saved::STATE.eq(state))
        .order_by_desc("created_at")
        .page(Page {
            offset: 0,
            limit: 100,
        })
        .all()?;
    let ids: Vec<String> = found
        .iter()
        .filter(|saved| !saved.room.is_empty())
        .map(|saved| saved.event.clone())
        .collect();
    let entries = if ids.is_empty() {
        Vec::new()
    } else {
        chat::events(caller, &ids)?
    };
    let now = Timestamp::now();
    let mut lines: Vec<SavedLine> = found
        .into_iter()
        .map(|saved| {
            let entry = entries.iter().find(|entry| entry.id == saved.event);
            let room = rooms.iter().find(|room| room.id == saved.room);
            SavedLine {
                id: saved.id,
                room_name: room.map_or_else(String::new, |room| room.name.clone()),
                by: entry.map_or_else(String::new, |entry| entry.sender_name.clone()),
                said_at: entry.map(|entry| entry.at),
                words: match entry {
                    Some(entry) => shortened(entry.text(), 200),
                    None if saved.room.is_empty() => saved.words,
                    None => String::new(),
                },
                due: saved.remind_at.is_some_and(|at| at <= now),
                remind_at: saved.remind_at,
                room: saved.room,
                event: saved.event,
            }
        })
        .collect();
    lines.sort_by_key(|line| !line.due);
    Ok(lines)
}

fn place(caller: &Caller, room: &str, change: impl FnOnce(&mut Placement)) -> Result<()> {
    chat::summaries(caller, &[room.to_owned()])?
        .first()
        .ok_or_else(Error::not_found)?;
    acloud::db::statement(
        r#"INSERT INTO "placement" ("person", "room", "starred") VALUES ($1, $2, false)
            ON CONFLICT ("person", "room") DO NOTHING"#,
    )
    .bind(caller.id.clone())
    .bind(room.to_owned())
    .execute()?;
    let mut found = Placement::query()
        .filter(Placement::PERSON.eq(caller.id.as_str()))
        .filter(Placement::ROOM.eq(room))
        .first()?
        .ok_or_else(Error::not_found)?;
    change(&mut found);
    found.update()?;
    live::inbox_changed(&caller.id)
}

pub fn star(caller: &Caller, room: &str, on: bool) -> Result<()> {
    place(caller, room, |place| place.starred = on)
}

pub fn mute(caller: &Caller, room: &str, on: bool) -> Result<()> {
    place(caller, room, |place| place.muted = on)
}

pub fn hide(caller: &Caller, room: &str, on: bool) -> Result<()> {
    if !on {
        return place(caller, room, |place| place.hidden_at = None);
    }
    let found = chat::summaries(caller, &[room.to_owned()])?;
    let latest = found
        .into_iter()
        .next()
        .ok_or_else(Error::not_found)?
        .latest
        .map(|entry| entry.id);
    if let Some(event) = &latest {
        let mark = chat::Mark {
            room: room.to_owned(),
            event: event.clone(),
        };
        crate::writing::read_up_to(caller, vec![mark])?;
    }
    place(caller, room, |place| {
        place.hidden_at = Some(latest.unwrap_or_default());
    })
}

pub fn unread_from(caller: &Caller, room: &str, event: &str) -> Result<()> {
    place(caller, room, |place| {
        place.unread_from = Some(event.to_owned());
    })
}

pub fn into_shelf(caller: &Caller, room: &str, shelf: Option<Id>) -> Result<()> {
    if let Some(id) = shelf {
        own_shelf(caller, id)?;
    }
    place(caller, room, |place| place.shelf = shelf)
}

pub fn own_shelf(caller: &Caller, id: Id) -> Result<Shelf> {
    let shelf = Shelf::get(id)?;
    if shelf.person != caller.id {
        return Err(Error::not_found());
    }
    Ok(shelf)
}
