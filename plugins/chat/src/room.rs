use std::cmp::Reverse;
use std::collections::HashMap;

use crate::messenger::{self as chat, Details, Entry, Member, Notify, Position, Timeline};
use acloud::prelude::*;

use crate::context::{Caller, shortened};
use crate::frame::{Status, statuses};
use crate::messages::{Around, MessageView, Quote, quote_of, shown};
use crate::sealing::{self, SealedRoom};
use crate::tables::{Bookmark, Draft, Follow, Placement};
use crate::tags::{self, TagLine};

const PER_VIEW: u32 = 50;
const PER_THREAD: u32 = 100;
const LONGEST_PIN: usize = 2000;
const LETTERS_OF_PINS: usize = 50_000;
const HEAVIEST: usize = 120_000;
const WEIGHT_OF_A_MESSAGE: usize = 600;
const MOST_MEMBERS: usize = 500;
const MOST_SEEN: usize = 300;
const MOST_PAGES: u8 = 5;

#[data]
#[derive(Default)]
pub struct Place {
    pub at: Option<String>,
    pub before: Option<String>,
    pub after: Option<String>,
    pub thread: Option<String>,
    pub panel: Option<String>,
    pub pages: Option<u8>,
    pub list: Option<String>,
    pub file: Option<String>,
    pub folder: Option<Id>,
    pub sort: Option<String>,
    pub down: Option<bool>,
    pub skip: Option<i64>,
}

#[data]
#[derive(Clone)]
pub struct MemberView {
    pub person: String,
    pub name: String,
    pub role: String,
    pub membership: String,
    pub status: Status,
}

#[data]
pub struct Seen {
    pub name: String,
    pub event: String,
}

#[data]
pub struct ThreadView {
    pub root: String,
    pub messages: Vec<MessageView>,
    pub older: Option<String>,
    pub following: bool,
    pub draft: String,
}

#[data]
pub struct BookmarkView {
    pub id: Id,
    pub title: String,
    pub address: String,
}

#[data]
pub struct RoomHead {
    pub id: String,
    pub topic: String,
    pub can_send: bool,
    pub can_begin: bool,
    pub led: bool,
    pub can_invite: bool,
    pub can_manage: bool,
    pub notify: String,
    pub draft: String,
    pub drawn: Timestamp,
    pub lookout: bool,
    pub people: usize,
    pub members: Vec<MemberView>,
    pub bookmarks: Vec<BookmarkView>,
    pub wishes: Vec<WishView>,
    pub read_up_to: Option<String>,
    pub latest: Option<String>,
    pub flagged: Option<String>,
    pub tags: Vec<TagLine>,
    pub sealed: Option<SealedRoom>,
}

#[data]
pub struct WishView {
    pub person: String,
    pub name: String,
}

pub struct Opened {
    pub head: RoomHead,
    pub messages: Vec<MessageView>,
    pub older: Option<String>,
    pub newer: Option<String>,
    pub thread: Option<ThreadView>,
    pub pins: Vec<MessageView>,
    pub seen: Vec<Seen>,
    pub typing: Vec<String>,
}

impl RoomHead {
    pub fn closed(room: &str, topic: &str) -> Self {
        Self {
            id: room.to_owned(),
            topic: topic.to_owned(),
            can_send: false,
            can_begin: false,
            led: false,
            can_invite: false,
            can_manage: false,
            notify: "everything".to_owned(),
            draft: String::new(),
            drawn: Timestamp::now(),
            lookout: false,
            people: 0,
            members: Vec::new(),
            bookmarks: Vec::new(),
            wishes: Vec::new(),
            read_up_to: None,
            latest: None,
            flagged: None,
            tags: Vec::new(),
            sealed: None,
        }
    }
}

pub fn role_of(power: i32) -> &'static str {
    match power {
        100.. => "admin",
        50..=99 => "moderator",
        _ => "member",
    }
}

fn members(me: &str, details: &Details) -> Result<Vec<MemberView>> {
    let mut first: Vec<&Member> = details.members.iter().collect();
    first.sort_by_cached_key(|member| {
        let turn = (member.person != me, Reverse(member.power));
        (turn, member.name.to_lowercase())
    });
    first.truncate(MOST_MEMBERS);
    let ids: Vec<String> = first.iter().map(|member| member.person.clone()).collect();
    let mut known = statuses(&ids)?;
    let mut found: Vec<MemberView> = first
        .into_iter()
        .map(|member| {
            let person = member.person.clone();
            MemberView {
                status: known.remove(&person).unwrap_or_default(),
                person,
                name: member.name.clone(),
                role: role_of(member.power).to_owned(),
                membership: member.membership.clone(),
            }
        })
        .collect();
    found.sort_by_key(|member| member.name.to_lowercase());
    Ok(found)
}

fn position(place: &Place) -> Position {
    match (&place.at, &place.before, &place.after) {
        (Some(event), _, _) => Position::Around(event.clone()),
        (_, Some(cursor), _) => Position::Before(cursor.clone()),
        (_, _, Some(cursor)) => Position::After(cursor.clone()),
        _ => Position::Newest,
    }
}

pub fn quotes(caller: &Caller, entries: &[Entry]) -> Result<HashMap<String, Quote>> {
    let mut wanted: Vec<String> = entries
        .iter()
        .filter(|entry| entry.reply_to != entry.thread)
        .filter_map(|entry| entry.reply_to.clone())
        .collect();
    wanted.sort();
    wanted.dedup();
    wanted.truncate(100);
    if wanted.is_empty() {
        return Ok(HashMap::new());
    }
    let found = chat::events(caller, &wanted)?;
    Ok(found
        .iter()
        .map(|entry| (entry.id.clone(), quote_of(entry)))
        .collect())
}

fn thread(
    caller: &Caller,
    room: &str,
    root: &str,
    around: &mut Around,
    drafts: &HashMap<String, String>,
) -> Result<ThreadView> {
    let line = chat::read(caller, room, Some(root), &Position::Newest, PER_THREAD)?;
    let mut entries = line.events;
    if !entries.iter().any(|entry| entry.id == root) {
        let first = chat::events(caller, &[root.to_owned()])?;
        let first = first.into_iter().find(|entry| entry.room == room);
        entries.insert(0, first.ok_or_else(Error::not_found)?);
    }
    around.quoted.extend(quotes(caller, &entries)?);
    let following = Follow::query()
        .filter(Follow::PERSON.eq(&caller.id))
        .filter(Follow::EVENT.eq(root))
        .first()?
        .is_some_and(|follow| follow.following);
    Ok(ThreadView {
        messages: entries
            .into_iter()
            .map(|entry| shown(entry, around))
            .collect(),
        older: line.previous,
        following,
        draft: drafts.get(root).cloned().unwrap_or_default(),
        root: root.to_owned(),
    })
}

pub fn brief(mut entry: Entry, letters: usize) -> Entry {
    if entry.kind != "encrypted" {
        entry.text = shortened(&entry.text, letters);
    }
    entry
}

fn pinned(caller: &Caller, room: &str, around: &Around) -> Result<Vec<MessageView>> {
    let ids: Vec<String> = around.pinned.iter().take(100).cloned().collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let letters = LONGEST_PIN.min(LETTERS_OF_PINS / ids.len());
    let mut found = chat::named(caller, &ids, |entry| brief(entry, letters))?;
    found.retain(|entry| entry.room == room && !entry.redacted);
    found.sort_by_key(|entry| ids.iter().position(|id| *id == entry.id));
    Ok(found
        .into_iter()
        .map(|entry| shown(entry, around))
        .collect())
}

fn head(caller: &Caller, details: &Details, draft: String) -> Result<RoomHead> {
    let room = details.room.id.as_str();
    let bookmarks = Bookmark::query()
        .filter(Bookmark::ROOM.eq(room))
        .order_by("title")
        .all()?;
    let wishes = if details.can_invite {
        crate::channels::wishes(room)?
    } else {
        Vec::new()
    };
    let flagged = Placement::query()
        .filter(Placement::PERSON.eq(caller.id.as_str()))
        .filter(Placement::ROOM.eq(room))
        .first()?
        .and_then(|place| place.unread_from);
    Ok(RoomHead {
        id: room.to_owned(),
        topic: details.room.topic.clone(),
        can_send: details.can_send,
        can_begin: details.can_begin,
        led: details.led,
        can_invite: details.can_invite,
        can_manage: details.can_manage,
        notify: match details.notify {
            Notify::Mentions => "mentions",
            Notify::Nothing => "nothing",
            _ => "everything",
        }
        .to_owned(),
        draft,
        drawn: Timestamp::now(),
        lookout: crate::lookout::is_on(&caller.id, room)?,
        people: details.members.iter().filter(|one| one.is_inside()).count(),
        members: members(&caller.id, details)?,
        bookmarks: bookmarks
            .into_iter()
            .map(|mark| BookmarkView {
                id: mark.id,
                title: mark.title,
                address: mark.address,
            })
            .collect(),
        wishes,
        read_up_to: details
            .receipts
            .iter()
            .find(|receipt| receipt.person == caller.id)
            .map(|receipt| receipt.event.clone()),
        latest: details.room.latest.as_ref().map(|entry| entry.id.clone()),
        flagged,
        tags: tags::of_room(caller, room)?,
        sealed: sealing::sealed(caller, details)?,
    })
}

fn drafts(me: &str, room: &str) -> Result<HashMap<String, String>> {
    let found = Draft::query()
        .filter(Draft::PERSON.eq(me))
        .filter(Draft::ROOM.eq(room))
        .all()?;
    Ok(found
        .into_iter()
        .map(|draft| (draft.thread, draft.text))
        .collect())
}

fn read(caller: &Caller, room: &str, place: &Place) -> Result<Timeline> {
    let mut line = chat::read(caller, room, None, &position(place), PER_VIEW)?;
    for _ in 1..place.pages.unwrap_or(1).min(MOST_PAGES) {
        let weight: usize = line
            .events
            .iter()
            .map(|entry| entry.text.len() + WEIGHT_OF_A_MESSAGE)
            .sum();
        let Some(earlier) = line.previous.take_if(|_| weight < HEAVIEST) else {
            break;
        };
        let mut more = chat::read(caller, room, None, &Position::Before(earlier), PER_VIEW)?;
        more.events.append(&mut line.events);
        line.events = more.events;
        line.previous = more.previous;
    }
    Ok(line)
}

pub fn open(caller: &Caller, room: &str, place: &Place) -> Result<Opened> {
    let details = chat::open(caller, room)?;
    remember_name(&details)?;
    let mut around = crate::messages::around(caller, &details)?;
    let mut drafts = drafts(&caller.id, room)?;
    let line = read(caller, room, place)?;
    around.quoted = quotes(caller, &line.events)?;
    let messages: Vec<MessageView> = line
        .events
        .into_iter()
        .map(|entry| shown(entry, &around))
        .collect();
    let thread = match &place.thread {
        Some(root) => Some(thread(caller, room, root, &mut around, &drafts)?),
        None => None,
    };
    let pins = pinned(caller, room, &around)?;
    let seen = details
        .receipts
        .iter()
        .filter(|receipt| receipt.person != caller.id)
        .filter(|receipt| messages.iter().any(|message| message.id == receipt.event))
        .filter_map(|receipt| {
            Some(Seen {
                name: around.names.get(&receipt.person)?.clone(),
                event: receipt.event.clone(),
            })
        })
        .take(MOST_SEEN)
        .collect();
    let typing = details
        .typing
        .iter()
        .filter(|person| **person != caller.id)
        .filter_map(|person| around.names.get(person).cloned())
        .collect();
    Ok(Opened {
        head: head(caller, &details, drafts.remove("").unwrap_or_default())?,
        messages,
        older: line.previous,
        newer: line.next,
        thread,
        pins,
        seen,
        typing,
    })
}

fn remember_name(details: &Details) -> Result<()> {
    let room = &details.room;
    acloud::db::statement(
        r#"UPDATE "channel" SET "name" = $2, "topic" = $3
            WHERE "room" = $1 AND ("name" <> $2 OR "topic" <> $3)"#,
    )
    .bind(room.id.clone())
    .bind(room.name.clone())
    .bind(room.topic.clone())
    .execute()
    .map(drop)
}
