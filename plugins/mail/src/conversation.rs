use std::collections::BTreeMap;

use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::category;
use crate::doc;
use crate::drawn;
use crate::farewell;
use crate::filters;
use crate::invitation;
use crate::listing::Sight;
use crate::mailbox::{self, Contact, Head, Kind, Letter, Part};
use crate::peek;
use crate::people;
use crate::proof::{Outcome, Proof};
use crate::subscriptions;
use crate::tables::Filter;
use crate::twins::twins;

const OPENED: usize = 6;
const MOST_DRAWN: usize = 600_000;
const LEAST_DRAWN: usize = 20_000;
const MOST_READ: usize = 440_000;
const LEAST_READ: usize = 40_000;
const LARGEST_SHOWN: u64 = 20 * 1024 * 1024;
const LARGEST_UNPACKED: u64 = 28 * 1024 * 1024;

#[data]
#[derive(Clone)]
pub struct Attached {
    pub ready: bool,
    pub huge: bool,
    pub index: u32,
    pub name: String,
    pub media_type: String,
    pub size: u64,
    pub picture: bool,
    pub inside: bool,
    pub readable: bool,
    pub key: String,
}

#[data]
pub struct Origin {
    pub from: String,
    pub mailed: String,
    pub signed: String,
    pub forged: bool,
    pub open: bool,
}

#[data]
pub struct Leave {
    pub link: String,
    pub at_once: bool,
    pub state: String,
}

#[data]
pub struct Body {
    pub files: Vec<Attached>,
    pub reply_to: Vec<Contact>,
    pub bcc: Vec<Contact>,
    pub unsubscribe: Option<Leave>,
    pub message_id: String,
    pub invitation: Option<u32>,
    pub origin: Option<Origin>,
    pub blocks: Vec<Value>,
    pub hidden: u32,
    pub cut: bool,
}

#[data]
pub struct Message {
    pub id: String,
    pub from: Contact,
    pub to: Vec<Contact>,
    pub cc: Vec<Contact>,
    pub mine: bool,
    pub at: Timestamp,
    pub read: bool,
    pub starred: bool,
    pub draft: bool,
    pub leaving: bool,
    pub kind: Kind,
    pub preview: String,
    pub files: bool,
    pub labels: Vec<String>,
    pub blocked: bool,
    pub twin: String,
    pub body: Option<Body>,
}

#[data]
pub struct Conversation {
    pub id: String,
    pub subject: String,
    pub labels: Vec<String>,
    pub category: String,
    pub messages: Vec<Message>,
    pub hidden: u32,
    pub muted: bool,
    pub until: Option<Timestamp>,
    pub inbox: bool,
    pub away: Option<Kind>,
    pub with_files: bool,
}

fn attached(message: &str, part: &Part, pictures: &[u32]) -> Attached {
    let shown = ["image/png", "image/jpeg", "image/gif", "image/webp"];
    let is_picture = shown.contains(&part.media_type.as_str());
    let is_near = is_picture && part.size <= LARGEST_SHOWN;
    Attached {
        inside: is_near && pictures.contains(&part.index),
        index: part.index,
        name: part.name.clone(),
        media_type: part.media_type.clone(),
        size: part.size,
        ready: false,
        huge: part.size > LARGEST_UNPACKED,
        picture: is_picture,
        readable: peek::is_text(&part.name, &part.media_type)
            || peek::is_document(&part.name, &part.media_type, part.size),
        key: format!("{message}-{}", part.index),
    }
}

fn origin(proof: &Proof) -> Origin {
    let mailed = match proof.spf == Outcome::Pass {
        true => proof.mailed.clone(),
        false => String::new(),
    };
    Origin {
        from: proof.from.clone(),
        mailed,
        signed: proof.signed.clone(),
        forged: proof.is_forged(),
        open: proof.is_open(),
    }
}

fn leave(letter: &Letter, blocks: &[Value]) -> Result<Option<Leave>> {
    let Some(way) = subscriptions::way_out_shown(letter, blocks) else {
        return Ok(None);
    };
    let said = farewell::to(&mailbox::person()?, &letter.from.address)?;
    Ok(Some(Leave {
        link: way.link,
        at_once: way.at_once,
        state: said.map_or_else(String::new, |said| said.state),
    }))
}

struct Whole {
    to: Vec<Contact>,
    cc: Vec<Contact>,
    body: Body,
}

struct Room {
    drawn: usize,
    read: usize,
}

fn body(letter: Letter, room: &mut Room) -> Result<Whole> {
    let most = room.drawn.min(drawn::ROOM);
    let drawn = mailbox::drawn(&letter.head.id, most, room.read.min(drawn::LONGEST_HTML))?;
    let size: usize = drawn.blocks.iter().map(|one| one.to_string().len()).sum();
    room.drawn = room.drawn.saturating_sub(size).max(LEAST_DRAWN);
    room.read = room.read.saturating_sub(drawn.read).max(LEAST_READ);
    let body = Body {
        files: letter
            .parts
            .iter()
            .filter(|part| !invitation::is_twin(part, &letter.parts))
            .map(|part| attached(&letter.head.id, part, &drawn.pictures))
            .collect(),
        invitation: invitation::among(&letter.parts),
        origin: letter.proof.as_ref().map(origin),
        unsubscribe: leave(&letter, &drawn.blocks)?,
        message_id: letter.message_id.unwrap_or_default(),
        reply_to: letter.reply_to,
        bcc: letter.bcc,
        blocks: drawn.blocks,
        hidden: drawn.hidden,
        cut: drawn.is_cut,
    };
    Ok(Whole {
        to: letter.to,
        cc: letter.cc,
        body,
    })
}

fn bodies(ids: &[String]) -> Result<BTreeMap<String, Whole>> {
    let mut room = Room {
        drawn: MOST_DRAWN,
        read: MOST_READ,
    };
    let mut found = BTreeMap::new();
    for letter in mailbox::letters_without_text(ids)?.into_iter().rev() {
        found.insert(letter.head.id.clone(), body(letter, &mut room)?);
    }
    Ok(found)
}

fn kind_of(sight: &Sight<'_>, head: &Head) -> Kind {
    let mut kinds = head.folders.iter().filter_map(|id| sight.folders.get(id));
    kinds.next().map_or(Kind::Folder, |folder| folder.kind)
}

fn visible(sight: &Sight<'_>, heads: Vec<Head>) -> (Vec<Head>, u32) {
    let all_away = heads.iter().all(|head| sight.is_away(head));
    if all_away {
        return (heads, 0);
    }
    let (away, kept): (Vec<Head>, Vec<Head>) =
        heads.into_iter().partition(|head| sight.is_away(head));
    let told = away.iter().filter(|head| !sight.is_draft(head)).count();
    (kept, u32::try_from(told).unwrap_or(0))
}

fn opened(sight: &Sight<'_>, heads: &[Head], more: &[String]) -> Vec<String> {
    let last = heads.iter().rev().find(|head| !sight.is_draft(head));
    let unread = heads.iter().filter(|head| !head.read && !head.draft);
    let mut ids: Vec<String> = more.to_vec();
    ids.retain(|id| heads.iter().any(|head| head.id == *id));
    for head in last.into_iter().chain(unread.rev().take(OPENED)) {
        if !ids.contains(&head.id) {
            ids.push(head.id.clone());
        }
    }
    ids.truncate(mailbox::LETTERS_AT_ONCE);
    ids
}

fn message(
    sight: &Sight<'_>,
    blocks: &[Filter],
    head: Head,
    whole: Option<Whole>,
) -> Result<Message> {
    let (to, cc, body) = match whole {
        Some(whole) => (whole.to, whole.cc, Some(whole.body)),
        None => (
            people::read(&head.recipients),
            people::read(&head.copies),
            None,
        ),
    };
    Ok(Message {
        from: Contact {
            name: people::sender(&head),
            address: head.address.clone(),
        },
        to,
        cc,
        mine: sight.me.is(&head.address),
        at: head.at,
        read: head.read,
        starred: head.starred,
        draft: sight.is_draft(&head),
        leaving: sight.leaving.contains(&head.id),
        kind: kind_of(sight, &head),
        files: head.files,
        blocked: blocks
            .iter()
            .any(|one| filters::is_blocked(one, &head.address)),
        preview: doc::lead(&head.preview).to_owned(),
        labels: head.labels,
        twin: String::new(),
        body,
        id: head.id,
    })
}

pub fn load(sight: &Sight<'_>, talk: &str, more: &[String]) -> Result<Option<Conversation>> {
    let mut heads = mailbox::heads(&[talk.to_owned()])?;
    if heads.is_empty() {
        return Ok(None);
    }
    heads.sort_by_key(|head| (head.at, head.id.parse::<i64>().unwrap_or(0)));
    let (mut heads, hidden) = visible(sight, heads);
    let double = twins(sight.me, sight.folders, &heads);
    heads.retain(|head| !double.iter().any(|twin| twin.sent == head.id));
    let mut bodies = bodies(&opened(sight, &heads, more))?;
    let blocks = filters::own(&sight.me.id)?;
    let mut labels: Vec<String> = Vec::new();
    let inbox = sight.folders.of(Kind::Inbox)?;
    let subject = heads
        .iter()
        .map(|head| head.subject.clone())
        .find(|one| !one.is_empty());
    let is_inbox = heads.iter().any(|head| head.is_in(inbox));
    let category = heads.iter().find_map(category::of).unwrap_or("primary");
    let category = category.to_owned();
    let away = heads.last().filter(|head| sight.is_away(head));
    let away = away.map(|head| kind_of(sight, head));
    let mut messages = Vec::with_capacity(heads.len());
    for head in heads {
        for label in head
            .labels
            .iter()
            .filter(|label| crate::labels::is_label(label))
        {
            if !labels.contains(label) {
                labels.push(label.clone());
            }
        }
        let body = bodies.remove(&head.id);
        messages.push(message(sight, &blocks, head, body)?);
    }
    for twin in double {
        let shown = messages.iter_mut().find(|one| one.id == twin.received);
        if let Some(shown) = shown {
            shown.twin = twin.sent;
        }
    }
    Ok(Some(Conversation {
        id: talk.to_owned(),
        subject: subject.unwrap_or_default(),
        labels,
        category,
        hidden,
        muted: sight.muted.contains(talk),
        until: sight.snoozed.get(talk).copied(),
        inbox: is_inbox,
        away,
        with_files: false,
        messages,
    }))
}
