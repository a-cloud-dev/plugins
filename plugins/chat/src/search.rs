use crate::messenger::{self as chat, Entry, Position};
use acloud::prelude::*;

use crate::context::{Caller, shortened};
use crate::frame::{RoomLine, saved_events};
use crate::messages::{Around, MessageView, shown};
use crate::people::PersonLine;
use crate::tables::Pin;

const PER_ANSWER: usize = 40;
const LONGEST_HIT: usize = 400;
const LEAD: usize = 100;
const PER_CALL: u32 = 50;
const MOST_CALLS: usize = 6;

const LEAST_NAME: usize = 2;
const MOST_PEOPLE: usize = 5;

#[data]
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Wanted {
    pub words: Vec<String>,
    pub without: Vec<String>,
    pub from: Vec<String>,
    pub inside: Vec<String>,
    pub outside: Vec<String>,
    pub has: Vec<String>,
    pub before: Option<Timestamp>,
    pub after: Option<Timestamp>,
    pub in_thread: bool,
    pub saved: bool,
    pub room: Option<String>,
}

#[data]
pub struct Hit {
    pub message: MessageView,
    pub room_name: String,
    pub direct: bool,
}

#[data]
#[derive(Default)]
pub struct Found {
    pub hits: Vec<Hit>,
    pub next: Option<String>,
}

fn pieces(query: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut piece = String::new();
    let mut quoted = false;
    for letter in query.chars() {
        match letter {
            '"' => quoted = !quoted,
            _ if letter.is_whitespace() && !quoted => {
                found.push(std::mem::take(&mut piece));
            }
            _ => piece.push(letter),
        }
    }
    found.push(piece);
    found.retain(|one| !one.trim().is_empty());
    found
}

fn day(text: &str, offset_minutes: i64, days_later: i64) -> Option<Timestamp> {
    let start: Timestamp = format!("{text}T00:00:00Z").parse().ok()?;
    let seconds = start.unix_seconds() + days_later * 86_400 + offset_minutes * 60;
    Some(Timestamp::from_unix_seconds(seconds))
}

fn plain(value: &str) -> String {
    value.trim_start_matches(['@', '#']).trim().to_lowercase()
}

pub fn parsed(query: &str, offset_minutes: i64) -> Wanted {
    let mut wanted = Wanted::default();
    for piece in pieces(query) {
        let Some((name, value)) = piece.split_once(':').filter(|(_, value)| !value.is_empty())
        else {
            match piece.strip_prefix('-') {
                Some(word) if !word.is_empty() => wanted.without.push(word.to_lowercase()),
                _ => wanted.words.push(piece),
            }
            continue;
        };
        match name.to_lowercase().as_str() {
            "from" => wanted.from.push(plain(value)),
            "in" => wanted.inside.push(plain(value)),
            "-in" => wanted.outside.push(plain(value)),
            "has" => wanted.has.push(value.trim_matches(':').to_lowercase()),
            "before" => wanted.before = day(value, offset_minutes, 0),
            "after" => wanted.after = day(value, offset_minutes, 1),
            "on" => {
                wanted.after = day(value, offset_minutes, 0);
                wanted.before = day(value, offset_minutes, 1);
            }
            "is" if value == "thread" => wanted.in_thread = true,
            "is" if value == "saved" => wanted.saved = true,
            _ => wanted.words.push(piece),
        }
    }
    wanted
}

struct Asked<'a> {
    wanted: &'a Wanted,
    caller: &'a Caller,
    rooms: &'a [RoomLine],
    around: Around,
}

fn is_file(what: &str) -> bool {
    matches!(what, "file" | "datei")
}

fn has(entry: &Entry, what: &str, around: &Around) -> bool {
    match what {
        _ if is_file(what) => entry.file.is_some() || entry.node.is_some(),
        "link" => entry.text().contains("http://") || entry.text().contains("https://"),
        "pin" => around.pinned.contains(&entry.id),
        "reaction" => !entry.reactions.is_empty(),
        emoji => entry.reactions.iter().any(|given| given.key == emoji),
    }
}

impl Asked<'_> {
    fn fits(&self, entry: &Entry) -> bool {
        let wanted = self.wanted;
        let text = entry.text().to_lowercase();
        let sender = entry.sender_name.to_lowercase();
        let mine = entry.person == self.caller.id;
        let from = |name: &String| {
            (mine && matches!(name.as_str(), "me" | "mir")) || sender.contains(name.as_str())
        };
        entry.is_message()
            && !entry.redacted
            && wanted
                .words
                .iter()
                .all(|word| text.contains(&word.to_lowercase()))
            && !wanted.without.iter().any(|word| text.contains(word))
            && (wanted.from.is_empty() || wanted.from.iter().any(from))
            && wanted.has.iter().all(|what| has(entry, what, &self.around))
            && wanted.before.is_none_or(|limit| entry.at < limit)
            && wanted.after.is_none_or(|limit| entry.at >= limit)
            && (!wanted.in_thread || entry.thread.is_some())
            && (!wanted.saved || self.around.saved.contains(&entry.id))
            && !self.is_outside(&entry.room)
    }

    fn is_outside(&self, room: &str) -> bool {
        self.rooms
            .iter()
            .find(|line| line.id == room)
            .is_some_and(|line| {
                let name = line.name.to_lowercase();
                self.wanted.outside.contains(&name)
            })
    }

    fn room(&self) -> Result<Option<&str>> {
        if let Some(id) = &self.wanted.room {
            let known = self.rooms.iter().find(|line| line.id == *id);
            return known
                .map(|line| Some(line.id.as_str()))
                .ok_or_else(Error::not_found);
        }
        let Some(name) = self.wanted.inside.first() else {
            return Ok(None);
        };
        let exact = self
            .rooms
            .iter()
            .find(|line| line.name.to_lowercase() == *name);
        let near = || {
            self.rooms
                .iter()
                .find(|line| line.name.to_lowercase().contains(name.as_str()))
        };
        exact
            .or_else(near)
            .map(|line| Some(line.id.as_str()))
            .ok_or_else(Error::not_found)
    }

    fn sought<'a>(&self, room: Option<&'a str>) -> chat::Sought<'a> {
        let wanted = self.wanted;
        let mut words = wanted.words.clone();
        words.sort_by_key(|word| std::cmp::Reverse(word.len()));
        let is_own = |name: &String| matches!(name.as_str(), "me" | "mir");
        let (own, from): (Vec<String>, Vec<String>) = wanted.from.iter().cloned().partition(is_own);
        chat::Sought {
            words,
            without: wanted.without.clone(),
            from,
            mine: !own.is_empty(),
            room,
            files: wanted.has.iter().any(|what| is_file(what)),
            since: wanted.after,
            until: wanted.before,
        }
    }

    fn batch(
        &self,
        room: Option<&str>,
        after: Option<&str>,
    ) -> Result<(Vec<Entry>, Option<String>)> {
        let wanted = self.wanted;
        if !wanted.words.is_empty() {
            let found = chat::find(self.caller, &self.sought(room), after, PER_CALL)?;
            return Ok((found.events, found.next));
        }
        let Some(room) = room else {
            return Err(Error::invalid("problem.searchMore"));
        };
        if self.wanted.has.iter().any(|what| is_file(what)) {
            let found = chat::files(self.caller, room, after, PER_CALL)?;
            return Ok((found.events, found.next));
        }
        let from = after.map_or(Position::Newest, |at| Position::Before(at.to_owned()));
        let mut found = chat::read(self.caller, room, None, &from, PER_CALL)?;
        found.events.reverse();
        Ok((found.events, found.previous))
    }

    fn passed(&self, entries: &[Entry]) -> bool {
        self.wanted
            .after
            .is_some_and(|limit| entries.last().is_some_and(|entry| entry.at < limit))
    }
}

pub fn find(
    caller: &Caller,
    rooms: &[RoomLine],
    wanted: &Wanted,
    after: Option<String>,
) -> Result<Found> {
    let pinned = if wanted.has.iter().any(|what| what == "pin") {
        let known = Pin::query().filter(Pin::ROOM.is_in(rooms.iter().map(|room| room.id.clone())));
        known.all()?.into_iter().map(|pin| pin.event).collect()
    } else {
        Default::default()
    };
    let asked = Asked {
        wanted,
        caller,
        rooms,
        around: Around {
            me: caller.id.clone(),
            saved: saved_events(&caller.id, None)?,
            pinned,
            ..Around::default()
        },
    };
    let Ok(room) = asked.room() else {
        return Ok(Found {
            hits: Vec::new(),
            next: None,
        });
    };
    let mut kept: Vec<Entry> = Vec::new();
    let mut next = after;
    for _ in 0..MOST_CALLS {
        let (entries, more) = asked.batch(room, next.as_deref())?;
        let is_past = asked.passed(&entries);
        kept.extend(entries.into_iter().filter(|entry| asked.fits(entry)));
        next = more.filter(|_| !is_past);
        if kept.len() >= PER_ANSWER || next.is_none() {
            break;
        }
    }
    let mut hits = hits(kept, &asked);
    crate::linked::fill(hits.iter_mut().map(|hit| &mut hit.message))?;
    Ok(Found { hits, next })
}

fn excerpt(text: &str, words: &[String]) -> String {
    if text.chars().count() <= LONGEST_HIT {
        return text.to_owned();
    }
    let lower = text.to_lowercase();
    let at = words
        .iter()
        .find_map(|word| lower.find(&word.to_lowercase()));
    let before = at.map_or(0, |at| lower[..at].chars().count());
    let skipped = before.saturating_sub(LEAD);
    let rest: String = text.chars().skip(skipped).collect();
    let start = if skipped > 0 { "…" } else { "" };
    format!("{start}{}", shortened(&rest, LONGEST_HIT))
}

fn hits(entries: Vec<Entry>, asked: &Asked<'_>) -> Vec<Hit> {
    entries
        .into_iter()
        .filter_map(|mut entry| {
            if entry.kind != "encrypted" {
                entry.text = excerpt(&entry.text, &asked.wanted.words);
            }
            let room = asked.rooms.iter().find(|room| room.id == entry.room)?;
            Some(Hit {
                room_name: room.name.clone(),
                direct: !room.is_channel(),
                message: shown(entry, &asked.around),
            })
        })
        .collect()
}

pub fn people(caller: &Caller, wanted: &Wanted, query: &str) -> Result<Vec<PersonLine>> {
    let words = wanted.words.join(" ");
    if words.chars().count() < LEAST_NAME || words != query.trim() {
        return Ok(Vec::new());
    }
    let mut found = crate::people::find(caller, &words)?;
    found.truncate(MOST_PEOPLE);
    Ok(found)
}
