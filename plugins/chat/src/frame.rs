use std::collections::{HashMap, HashSet};

use crate::messenger::{self as chat, Room};
use acloud::prelude::*;

use crate::context::{Caller, shortened};
use crate::tables::{Channel, Draft, Follow, Placement, Profile, Saved, Shelf};

const PER_PAGE: u32 = 100;
const MOST_PAGES: usize = 5;

#[data]
#[derive(Clone)]
pub struct RoomLine {
    pub id: String,
    pub name: String,
    pub topic: String,
    pub kind: String,
    pub listed: bool,
    pub encrypted: bool,
    pub invited: bool,
    pub unread: u32,
    pub mentions: u32,
    pub starred: bool,
    pub shelf: Option<Id>,
    pub draft: bool,
    pub said: String,
    pub by: String,
    pub at: Option<Timestamp>,
}

#[data]
#[derive(Clone)]
pub struct ShelfLine {
    pub id: Id,
    pub name: String,
}

#[data]
#[derive(Clone, Default)]
pub struct Status {
    pub emoji: String,
    pub words: String,
    pub until: Option<Timestamp>,
    pub away: bool,
}

#[data]
#[derive(Clone)]
pub struct Frame {
    pub me: String,
    pub name: String,
    pub status: Status,
    pub rooms: Vec<RoomLine>,
    pub more_rooms: bool,
    pub shelves: Vec<ShelfLine>,
    pub drafts: i64,
    pub due: i64,
}

impl RoomLine {
    pub fn is_channel(&self) -> bool {
        self.kind == "channel"
    }

    pub fn is_unread(&self) -> bool {
        self.unread > 0
    }
}

pub fn is_direct(kind: &str) -> bool {
    matches!(kind, "dm" | "direct")
}

pub fn status_of(profile: &Profile) -> Status {
    let over = profile.until.is_some_and(|until| until < Timestamp::now());
    if over {
        return Status {
            away: profile.away,
            ..Status::default()
        };
    }
    Status {
        emoji: profile.emoji.clone(),
        words: profile.words.clone(),
        until: profile.until,
        away: profile.away,
    }
}

pub fn statuses(people: &[String]) -> Result<HashMap<String, Status>> {
    if people.is_empty() {
        return Ok(HashMap::new());
    }
    let found = Profile::query()
        .filter(Profile::PERSON.is_in(people.iter().cloned()))
        .all()?;
    Ok(found
        .iter()
        .map(|profile| (profile.person.clone(), status_of(profile)))
        .collect())
}

fn every_room() -> Result<(Vec<Room>, bool)> {
    let mut rooms = Vec::new();
    let mut next = None;
    for _ in 0..MOST_PAGES {
        let page = chat::rooms(next.as_deref(), PER_PAGE)?;
        rooms.extend(page.items);
        next = page.next;
        if next.is_none() {
            break;
        }
    }
    Ok((rooms, next.is_some()))
}

struct Own {
    places: HashMap<String, Placement>,
    drafts: HashSet<String>,
    channels: HashMap<String, Channel>,
}

fn own(me: &str) -> Result<Own> {
    let places = Placement::query()
        .filter(Placement::PERSON.eq(me))
        .all()?
        .into_iter()
        .map(|place| (place.room.clone(), place))
        .collect();
    let drafts = Draft::query()
        .filter(Draft::PERSON.eq(me))
        .all()?
        .into_iter()
        .map(|draft| draft.room)
        .collect();
    Ok(Own {
        places,
        drafts,
        channels: HashMap::new(),
    })
}

fn line(room: Room, own: &Own) -> RoomLine {
    let place = own.places.get(&room.id);
    let channel = own.channels.get(&room.id);
    let kind = if is_direct(&room.kind) {
        "direct"
    } else if channel.is_some_and(|found| found.gathering) {
        "group"
    } else {
        "channel"
    };
    let flagged = place.is_some_and(|found| found.unread_from.is_some());
    let latest = room.latest.as_ref();
    RoomLine {
        kind: kind.to_owned(),
        listed: channel.is_some_and(|found| found.listed),
        starred: place.is_some_and(|found| found.starred),
        shelf: place.and_then(|found| found.shelf),
        draft: own.drafts.contains(&room.id),
        said: latest.map_or_else(String::new, |entry| shortened(entry.text(), 90)),
        by: latest.map_or_else(String::new, |entry| entry.sender_name.clone()),
        at: latest.map(|entry| entry.at),
        unread: room.unread.max(u32::from(flagged)),
        mentions: room.mentions,
        encrypted: room.encrypted,
        invited: room.invited,
        topic: room.topic,
        name: room.name,
        id: room.id,
    }
}

pub fn rooms(me: &str) -> Result<(Vec<RoomLine>, bool)> {
    let (found, more) = every_room()?;
    let mut own = own(me)?;
    own.channels = Channel::query()
        .filter(Channel::ROOM.is_in(found.iter().map(|room| room.id.clone())))
        .all()?
        .into_iter()
        .map(|channel| (channel.room.clone(), channel))
        .collect();
    let lines = found.into_iter().map(|room| line(room, &own)).collect();
    Ok((lines, more))
}

pub fn frame(caller: &Caller) -> Result<Frame> {
    let me = caller.id.as_str();
    let (rooms, more_rooms) = rooms(me)?;
    let shelves = Shelf::query()
        .filter(Shelf::PERSON.eq(me))
        .order_by("position")
        .all()?
        .into_iter()
        .map(|shelf| ShelfLine {
            id: shelf.id,
            name: shelf.name,
        })
        .collect();
    let counted: Option<(i64, i64)> = acloud::db::statement(
        r#"SELECT (SELECT count(*) FROM "draft" WHERE "person" = $1),
            (SELECT count(*) FROM "saved" WHERE "person" = $1 AND "state" = 'open' AND "remind_at" <= now())"#,
    )
    .bind(me.to_owned())
    .one()?;
    let (drafts, due) = counted.unwrap_or_default();
    let status = Profile::query()
        .filter(Profile::PERSON.eq(me))
        .first()?
        .map(|profile| status_of(&profile))
        .unwrap_or_default();
    Ok(Frame {
        me: caller.id.clone(),
        name: caller.name.clone(),
        status,
        rooms,
        more_rooms,
        shelves,
        drafts,
        due,
    })
}

pub fn followed(me: &str, limit: usize) -> Result<Vec<Follow>> {
    let mut found = Follow::query()
        .filter(Follow::PERSON.eq(me))
        .filter(Follow::FOLLOWING.eq(true))
        .order_by_desc("touched_at")
        .page(Page::default())
        .all()?;
    found.truncate(limit);
    Ok(found)
}

pub fn saved_events(me: &str, room: Option<&str>) -> Result<HashSet<String>> {
    let mut query = Saved::query()
        .filter(Saved::PERSON.eq(me))
        .filter(Saved::STATE.eq("open"));
    if let Some(room) = room {
        query = query.filter(Saved::ROOM.eq(room));
    }
    Ok(query.all()?.into_iter().map(|saved| saved.event).collect())
}

pub fn waiting() -> Result<u32> {
    let (rooms, _) = every_room()?;
    Ok(rooms
        .iter()
        .map(|room| {
            if room.invited {
                1
            } else if is_direct(&room.kind) {
                room.unread
            } else {
                room.mentions
            }
        })
        .sum())
}
