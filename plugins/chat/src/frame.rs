use std::collections::{HashMap, HashSet};

use crate::messenger::{self as chat, Mark, Room};
use acloud::prelude::*;

use crate::calls::{self, Ringing};
use crate::company::{self, Companion};
use crate::context::{Caller, shortened, within};
use crate::datebook;
use crate::here;
use crate::sealing;
use crate::tables::{Channel, Draft, Meeting, Placement, Profile, Saved, Shelf, Teammate};
use crate::teams::{self, TeamLine};
use crate::urgency;

const PER_PAGE: u32 = 250;
const MOST_PAGES: usize = 2;
const LONGEST_TOPIC: usize = 120;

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
    pub muted: bool,
    pub shelf: Option<Id>,
    pub draft: bool,
    pub carries: bool,
    pub team: Option<Id>,
    pub general: bool,
    pub posts: bool,
    pub entering: bool,
    pub said: String,
    pub by: String,
    pub at: Option<Timestamp>,
    pub hidden: bool,
    pub level: String,
    pub mates: Vec<Companion>,
}

#[data]
#[derive(Clone)]
pub struct ShelfLine {
    pub id: Id,
    pub name: String,
}

#[data]
#[derive(Clone)]
pub struct Status {
    pub emoji: String,
    pub words: String,
    pub until: Option<Timestamp>,
    pub presence: String,
}

impl Default for Status {
    fn default() -> Self {
        Self {
            emoji: String::new(),
            words: String::new(),
            until: None,
            presence: "available".to_owned(),
        }
    }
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
    pub due: i64,
    pub news: i64,
    pub teams: Vec<TeamLine>,
    pub ringing: Option<Ringing>,
    pub calendar: bool,
    pub sealing: Option<String>,
    pub has_keys: bool,
    pub sealed_away: bool,
}

impl RoomLine {
    pub fn is_channel(&self) -> bool {
        self.kind == "channel"
    }
}

pub fn is_direct(kind: &str) -> bool {
    matches!(kind, "dm" | "direct")
}

pub fn status_of(profile: &Profile) -> Status {
    let over = profile.until.is_some_and(|until| until < Timestamp::now());
    if over {
        return Status {
            presence: profile.presence.clone(),
            ..Status::default()
        };
    }
    Status {
        emoji: profile.emoji.clone(),
        words: profile.words.clone(),
        until: profile.until,
        presence: profile.presence.clone(),
    }
}

pub fn statuses(people: &[String]) -> Result<HashMap<String, Status>> {
    if people.is_empty() {
        return Ok(HashMap::new());
    }
    let found = Profile::query()
        .filter(Profile::PERSON.is_in(people.iter().cloned()))
        .all()?;
    let mut known: HashMap<String, Status> = found
        .iter()
        .map(|profile| (profile.person.clone(), status_of(profile)))
        .collect();
    here::fill(people, &mut known)?;
    for person in calls::busy(people)? {
        known.entry(person).or_default().presence = "call".to_owned();
    }
    Ok(known)
}

fn every_room(caller: &Caller) -> Result<(Vec<Room>, bool)> {
    let mut rooms = Vec::new();
    let mut next = None;
    for _ in 0..MOST_PAGES {
        let page = chat::rooms(caller, next.as_deref(), PER_PAGE)?;
        rooms.extend(page.items);
        next = page.next;
        if next.is_none() {
            break;
        }
    }
    Ok((rooms, next.is_some()))
}

struct Own {
    me: String,
    levels: HashMap<String, String>,
    places: HashMap<String, Placement>,
    drafts: HashMap<String, String>,
    channels: HashMap<String, Channel>,
    meetings: HashSet<String>,
    teams: HashSet<Id>,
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
        .filter(Draft::THREAD.eq(""))
        .all()?
        .into_iter()
        .map(|draft| (draft.room, shortened(&draft.text, 90)))
        .collect();
    Ok(Own {
        me: me.to_owned(),
        levels: HashMap::new(),
        places,
        drafts,
        channels: HashMap::new(),
        meetings: HashSet::new(),
        teams: HashSet::new(),
    })
}

fn others_unread(room: &Room, me: &str) -> (u32, u32) {
    let is_answered = room.latest.as_ref().is_some_and(|entry| entry.person == me);
    if is_answered {
        (0, 0)
    } else {
        (room.unread, room.mentions)
    }
}

fn is_hidden(room: &Room, place: Option<&Placement>, kind: &str) -> bool {
    let Some(at) = place.and_then(|found| found.hidden_at.as_deref()) else {
        return false;
    };
    if kind == "channel" {
        return room.mentions == 0;
    }
    room.latest.as_ref().map_or("", |entry| entry.id.as_str()) == at
}

fn line(room: Room, own: &Own) -> RoomLine {
    let place = own.places.get(&room.id);
    let draft = own.drafts.get(&room.id);
    let channel = own.channels.get(&room.id);
    let kind = if is_direct(&room.kind) {
        "direct"
    } else if channel.is_some_and(|found| found.gathering) {
        "group"
    } else if own.meetings.contains(&room.id) {
        "meeting"
    } else {
        "channel"
    };
    let team = channel
        .and_then(|found| found.team)
        .filter(|team| own.teams.contains(team));
    let flagged = place.is_some_and(|found| found.unread_from.is_some());
    let latest = room.latest.as_ref();
    let (unread, mentions) = others_unread(&room, &own.me);
    RoomLine {
        hidden: is_hidden(&room, place, kind),
        mates: Vec::new(),
        level: latest
            .and_then(|entry| own.levels.get(&entry.id).cloned())
            .unwrap_or_default(),
        kind: kind.to_owned(),
        listed: channel.is_some_and(|found| found.listed),
        muted: place.is_some_and(|found| found.muted),
        starred: place.is_some_and(|found| found.starred),
        shelf: place.and_then(|found| found.shelf),
        draft: draft.is_some(),
        carries: draft.is_none() && latest.is_some_and(|entry| entry.carries),
        said: draft
            .cloned()
            .or_else(|| latest.map(|entry| shortened(&entry.text, 90)))
            .unwrap_or_default(),
        by: latest.map_or_else(String::new, |entry| entry.sender_name.clone()),
        at: latest.map(|entry| entry.at),
        unread: unread.max(u32::from(flagged)),
        mentions,
        encrypted: room.encrypted,
        invited: room.invited && team.is_none(),
        entering: room.invited && team.is_some(),
        general: channel.is_some_and(|found| found.general),
        posts: channel.is_some_and(|found| found.posts),
        team,
        topic: within(&room.topic, LONGEST_TOPIC),
        name: room.name,
        id: room.id,
    }
}

pub fn rooms(caller: &Caller, teams: &[TeamLine]) -> Result<(Vec<RoomLine>, bool)> {
    let (found, more) = every_room(caller)?;
    Ok((lines(caller, teams, found)?, more))
}

pub fn line_of(caller: &Caller, frame: &Frame, room: &str) -> Result<Option<RoomLine>> {
    let known = frame.rooms.iter().find(|line| line.id == room).cloned();
    if known.is_some() || !frame.more_rooms {
        return Ok(known);
    }
    let found = chat::summaries(caller, &[room.to_owned()])?;
    Ok(lines(caller, &frame.teams, found)?.pop())
}

fn lines(caller: &Caller, teams: &[TeamLine], found: Vec<Room>) -> Result<Vec<RoomLine>> {
    let mut own = own(&caller.id)?;
    own.teams = teams.iter().map(|team| team.id).collect();
    own.meetings = Meeting::query()
        .filter(Meeting::ROOM.is_in(found.iter().map(|room| room.id.clone())))
        .all()?
        .into_iter()
        .map(|meeting| meeting.room)
        .collect();
    own.channels = Channel::query()
        .filter(Channel::ROOM.is_in(found.iter().map(|room| room.id.clone())))
        .all()?
        .into_iter()
        .map(|channel| (channel.room.clone(), channel))
        .collect();
    let latest: Vec<String> = found
        .iter()
        .filter(|room| room.unread > 0)
        .filter_map(|room| room.latest.as_ref().map(|entry| entry.id.clone()))
        .collect();
    own.levels = urgency::of_events(&latest)?;
    let mut lines: Vec<RoomLine> = found.into_iter().map(|room| line(room, &own)).collect();
    company::fill(caller, &mut lines)?;
    Ok(lines)
}

pub fn frame(caller: &Caller) -> Result<Frame> {
    let me = caller.id.as_str();
    let teams = teams::lines(me)?;
    let (rooms, more_rooms) = rooms(caller, &teams)?;
    let ringing = calls::ringing(me, &rooms)?;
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
        r#"SELECT (SELECT count(*) FROM "saved" WHERE "person" = $1 AND "state" = 'open' AND "remind_at" <= now()),
            (SELECT count(*) FROM "notice" WHERE "person" = $1 AND NOT "seen"
                AND "event" NOT IN (SELECT value FROM jsonb_array_elements_text($2::jsonb)))"#,
    )
    .bind(me.to_owned())
    .bind(Json(ringing.events))
    .one()?;
    let (due, news) = counted.unwrap_or_default();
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
        due,
        news,
        teams,
        ringing: ringing.shown,
        calendar: datebook::is_there()?,
        sealing: sealing::keeper(caller)?,
        has_keys: sealing::has_keys(caller)?,
        sealed_away: sealing::is_away()?,
    })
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
    let caller = &crate::context::caller()?;
    let (rooms, _) = every_room(caller)?;
    let me = caller.id.clone();
    let own: Vec<Id> = Teammate::query()
        .filter(Teammate::PERSON.eq(me.as_str()))
        .all()?
        .into_iter()
        .map(|mate| mate.team)
        .collect();
    let entering: HashSet<String> = if own.is_empty() {
        HashSet::new()
    } else {
        let found = Channel::query().filter(Channel::TEAM.is_in(own.into_iter().map(Some)));
        found
            .all()?
            .into_iter()
            .map(|channel| channel.room)
            .collect()
    };
    Ok(rooms
        .iter()
        .map(|room| {
            let (unread, mentions) = others_unread(room, &me);
            if room.invited {
                u32::from(!entering.contains(&room.id))
            } else if is_direct(&room.kind) {
                unread
            } else {
                mentions
            }
        })
        .sum())
}

pub fn unread_marks(caller: &Caller) -> Result<Vec<Mark>> {
    let (rooms, _) = every_room(caller)?;
    let unread = rooms
        .into_iter()
        .filter(|room| room.unread > 0 && !room.invited);
    Ok(unread
        .filter_map(|room| {
            Some(Mark {
                event: room.latest?.id,
                room: room.id,
            })
        })
        .take(100)
        .collect())
}
