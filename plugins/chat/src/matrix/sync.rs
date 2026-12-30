use std::collections::{BTreeMap, BTreeSet};

use acloud::serde_json::{self, Map, Value, json};

use super::account;
use super::events::{self, Place};
use super::house::{House, Kept, Member, Receipt, Room, Said, Session, Span, Standing};
use super::keys;
use super::marks::{Marks, Seen, boundary, is_changed, marked, noted, remembered, unknown};
use super::names;
use super::purse::Purse;
use super::wire::{Answered, Ask, Refusal, Reply};

const USUAL: u32 = 20;
pub const MOST: u32 = 100;
pub const LONGEST_WAIT_MS: u64 = 30_000;
pub const HEROES: usize = 5;

pub struct Filter {
    pub limit: u32,
    pub lazy: bool,
}

impl Filter {
    fn read(house: &dyn House, asked: Option<&String>) -> Answered<Self> {
        let value = match asked {
            Some(text) if text.starts_with('{') => serde_json::from_str(text)
                .map_err(|_| Refusal::invalid("The filter is not JSON"))?,
            Some(id) => account::filter(house, id)?,
            None => Value::Null,
        };
        let limit = value
            .pointer("/room/timeline/limit")
            .and_then(Value::as_u64)
            .and_then(|limit| u32::try_from(limit).ok());
        let lazy = value.pointer("/room/state/lazy_load_members");
        Ok(Self {
            limit: limit.unwrap_or(USUAL).clamp(1, MOST),
            lazy: lazy.and_then(Value::as_bool).unwrap_or_default(),
        })
    }
}

pub struct Round<'a> {
    pub house: &'a dyn House,
    pub server: &'a str,
    pub me: &'a Session,
    pub filter: Filter,
    pub purse: &'a Purse,
}

pub struct Slice {
    pub said: Vec<Said>,
    pub limited: bool,
}

impl Slice {
    pub fn start(&self, room: &Room) -> Option<i64> {
        let first = self.said.first().map(|said| said.position);
        first.or(self.limited.then_some(room.last + 1))
    }
}

pub fn receipts(server: &str, found: &[Receipt]) -> Value {
    let mut content = json!({});
    for receipt in found {
        let (event, person) = (
            names::event(&receipt.event),
            names::user(&receipt.person, server),
        );
        content[event]["m.read"][person] = json!({ "ts": receipt.at });
    }
    content
}

impl Round<'_> {
    pub fn slice(&self, room: &Room, seen: Option<&Seen>) -> Answered<Slice> {
        let limit = self.purse.left(self.filter.limit);
        if let Some(seen) = seen {
            if room.last <= seen.last {
                return Ok(Slice {
                    said: Vec::new(),
                    limited: false,
                });
            }
            let span = Span {
                backward: false,
                from: Some(seen.last + 1),
                limit,
            };
            let page = self.house.page(&room.id, span)?;
            if !page.more {
                return Ok(Slice {
                    said: page.said,
                    limited: false,
                });
            }
        }
        let span = Span {
            backward: true,
            from: Some(room.last + 1),
            limit,
        };
        let mut page = self.house.page(&room.id, span)?;
        page.said.reverse();
        Ok(Slice {
            said: page.said,
            limited: page.more || seen.is_some(),
        })
    }

    fn facts(&self, place: &Place, slice: &Slice, whole: bool) -> Vec<Value> {
        let mut speakers: BTreeSet<&str> =
            slice.said.iter().map(|one| one.person.as_str()).collect();
        speakers.insert(&self.me.person.id);
        let shown: Vec<Member> = place
            .members
            .iter()
            .filter(|one| !self.filter.lazy || speakers.contains(one.person.id.as_str()))
            .cloned()
            .collect();
        let narrowed = Place {
            members: &shown,
            ..*place
        };
        if whole {
            let mut facts = events::state(place);
            facts.retain(|fact| fact["type"] != "m.room.member");
            facts.extend(shown.iter().map(|one| events::member(&narrowed, one)));
            return facts;
        }
        if self.filter.lazy && !slice.said.is_empty() {
            return shown
                .iter()
                .map(|one| events::member(&narrowed, one))
                .collect();
        }
        Vec::new()
    }

    fn summary(&self, members: &[Member]) -> Value {
        let count = |standing: Standing| {
            members
                .iter()
                .filter(|one| one.standing == standing)
                .count()
        };
        let heroes: Vec<String> = members
            .iter()
            .filter(|one| one.person.id != self.me.person.id)
            .take(HEROES)
            .map(|one| names::user(&one.person.id, self.server))
            .collect();
        json!({
            "m.joined_member_count": count(Standing::Joined),
            "m.invited_member_count": count(Standing::Invited),
            "m.heroes": heroes,
        })
    }

    fn joined(&self, room: &Room, seen: Option<&Seen>, kept: Vec<Value>) -> Answered<Value> {
        let slice = self.slice(room, seen)?;
        let moved = seen.is_none() || !slice.said.is_empty();
        let members = if moved {
            self.house.members(&room.id)?
        } else {
            Vec::new()
        };
        let place = Place {
            server: self.server,
            room,
            members: &members,
        };
        let mut brief = Vec::new();
        if seen.is_none_or(|seen| seen.read != room.read) {
            let found = self.house.receipts(&room.id)?;
            if !found.is_empty() {
                let content = receipts(self.server, &found);
                brief.push(json!({ "type": "m.receipt", "content": content }));
            }
        }
        if seen.map_or(!room.typing.is_empty(), |seen| seen.typing != room.typing) {
            let people: Vec<String> = room
                .typing
                .iter()
                .map(|person| names::user(person, self.server))
                .collect();
            brief.push(json!({ "type": "m.typing", "content": { "user_ids": people } }));
        }
        let events = events::events(&place, &slice.said);
        self.purse.spend(&events);
        let mut timeline = json!({ "events": events, "limited": slice.limited });
        if let Some(from) = slice.start(room) {
            timeline["prev_batch"] = json!(boundary(from));
        }
        let whole = seen.is_none() || slice.limited;
        let mut told = json!({
            "timeline": timeline,
            "state": { "events": self.facts(&place, &slice, whole) },
            "ephemeral": { "events": brief },
            "account_data": { "events": kept },
            "unread_notifications": { "notification_count": room.unread, "highlight_count": room.mentions },
        });
        if moved {
            told["summary"] = self.summary(&members);
        }
        Ok(told)
    }

    pub fn invited(&self, room: &Room) -> Answered<Value> {
        let members = self.house.members(&room.id)?;
        let place = Place {
            server: self.server,
            room,
            members: &members,
        };
        let me = names::user(&self.me.person.id, self.server);
        let maker = names::user(&room.made_by, self.server);
        let mut facts = events::state(&place);
        facts.retain(|fact| {
            fact["type"] != "m.room.member"
                || fact["state_key"] == me.as_str()
                || fact["state_key"] == maker.as_str()
        });
        let bare: Vec<Value> = facts
            .iter()
            .map(|fact| {
                json!({ "type": fact["type"], "state_key": fact["state_key"], "sender": fact["sender"], "content": fact["content"] })
            })
            .collect();
        Ok(json!({ "invite_state": { "events": bare } }))
    }

    pub fn parting(&self, room: &str) -> Answered<Option<Value>> {
        let gone = Room::left(room);
        let place = Place {
            server: self.server,
            room: &gone,
            members: &[],
        };
        let said = self.house.parting(room)?;
        Ok(said.map(|said| events::event(&place, &said)))
    }

    fn left(&self, room: &str) -> Answered<Value> {
        let told: Vec<Value> = self.parting(room)?.into_iter().collect();
        Ok(
            json!({ "timeline": { "events": told, "limited": false }, "state": { "events": [] }, "account_data": { "events": [] } }),
        )
    }
}

impl Room {
    fn left(room: &str) -> Self {
        Self {
            id: room.to_owned(),
            name: String::new(),
            topic: String::new(),
            direct: false,
            past: false,
            made_by: String::new(),
            made_at: 0,
            standing: Standing::Invited,
            last: 0,
            heard: 0,
            read: 0,
            unread: 0,
            mentions: 0,
            typing: Vec::new(),
            notify: super::house::Notify::Everything,
            sealed: false,
            least: 0,
        }
    }
}

fn told(
    round: &Round,
    rooms: &[Room],
    since: Option<&Marks>,
    kept: &mut BTreeMap<String, Vec<Value>>,
) -> Answered<Value> {
    let (mut join, mut invite, mut leave) = (Map::new(), Map::new(), Map::new());
    for room in rooms {
        let seen = since.and_then(|marks| marks.rooms.get(&room.id));
        let own = kept.remove(&room.id).unwrap_or_default();
        if own.is_empty() && !is_changed(room, seen) {
            continue;
        }
        let name = names::room(&room.id, round.server);
        if room.standing == Standing::Joined {
            let seen = seen.filter(|seen| seen.joined);
            join.insert(name, round.joined(room, seen, own)?);
        } else {
            invite.insert(name, round.invited(room)?);
        }
    }
    for room in since.into_iter().flat_map(|marks| marks.rooms.keys()) {
        if !rooms.iter().any(|one| one.id == *room) {
            leave.insert(names::room(room, round.server), round.left(room)?);
        }
    }
    Ok(json!({ "join": join, "invite": invite, "leave": leave }))
}

fn is_bare(value: &Value) -> bool {
    ["join", "invite", "leave"]
        .iter()
        .all(|part| value[part].as_object().is_none_or(Map::is_empty))
}

pub fn sorted(found: Vec<Kept>) -> (BTreeMap<String, Vec<Value>>, Vec<Value>) {
    let mut of_rooms: BTreeMap<String, Vec<Value>> = BTreeMap::new();
    let mut general = Vec::new();
    for one in found {
        if account::is_filter(&one.kind) {
            continue;
        }
        let event = json!({ "type": one.kind, "content": one.value });
        match one.room {
            Some(room) => of_rooms.entry(room).or_default().push(event),
            None => general.push(event),
        }
    }
    (of_rooms, general)
}

pub fn sync(house: &dyn House, me: &Session, ask: &Ask) -> Answered {
    let asked = ask.asked();
    let token = asked.get("since");
    let since: Option<Marks> = match token {
        Some(token) => Some(remembered(house, "", token)?.ok_or_else(unknown)?),
        None => None,
    };
    let is_full = asked.get("full_state").is_some_and(|text| text == "true");
    let server = house.server();
    let purse = Purse::default();
    let round = Round {
        house,
        server: &server,
        me,
        filter: Filter::read(house, asked.get("filter"))?,
        purse: &purse,
    };
    let rooms = house.rooms()?;
    let base = since.as_ref().filter(|_| !is_full);
    let (revision, found) = house.kept_since(base.map_or(0, |marks| marks.kept))?;
    let (mut kept, mut general) = sorted(found);
    let mut marks = marked(&rooms, revision);
    let locks = keys::locks(house, since.as_ref(), &mut marks)?;
    let taken = since.as_ref().map_or(0, |before| before.post);
    let (post, last) = keys::mail(house, taken)?;
    marks.post = last;
    let told = told(&round, &rooms, base, &mut kept)?;
    let is_quiet;
    if base.is_none_or(|before| before.levels() != marks.levels()) {
        is_quiet = false;
        general.extend(account::shown(&rooms, house, &server)?);
    } else {
        is_quiet = is_bare(&told)
            && general.is_empty()
            && post.is_empty()
            && since
                .as_ref()
                .is_some_and(|before| before.has_same_keys(&marks));
    }
    let next = match token {
        Some(token) if since.as_ref() == Some(&marks) => token.clone(),
        _ => noted(house, "", &marks)?,
    };
    let mut reply = Reply::from(json!({
        "next_batch": next,
        "rooms": told,
        "account_data": { "events": general },
        "presence": { "events": [] },
        "to_device": { "events": post },
        "device_lists": locks.lists,
        "device_one_time_keys_count": marks.keys,
        "device_unused_fallback_key_types": locks.spare,
    }));
    let wait = asked.get("timeout").and_then(|text| text.parse().ok());
    reply.wait = wait
        .filter(|_| is_quiet)
        .map(|wait: u64| wait.min(LONGEST_WAIT_MS))
        .filter(|wait| *wait > 0);
    Ok(reply)
}
