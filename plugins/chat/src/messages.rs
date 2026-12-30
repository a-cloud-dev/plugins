use std::collections::{HashMap, HashSet};

use crate::messenger::{Change, Details, Entry, Member};
use acloud::blobs::Blob;
use acloud::prelude::*;

use crate::context::{Caller, shortened};
use crate::frame::saved_events;
use crate::origins::{self, OriginView};
use crate::polls::{self, PollView};
use crate::tables::Pin;
use crate::urgency;

#[data]
#[derive(Clone)]
pub struct ReactionView {
    pub key: String,
    pub count: u32,
    pub names: Vec<String>,
    pub mine: Option<String>,
}

#[data]
#[derive(Clone)]
pub struct FileView {
    pub address: String,
    pub name: String,
    pub media_type: String,
    pub size: u64,
    pub ready: bool,
    pub node: Option<String>,
    pub way: String,
    pub hidden: bool,
}

impl FileView {
    pub fn hidden(node: &str) -> Self {
        Self {
            address: node.to_owned(),
            name: String::new(),
            media_type: String::new(),
            size: 0,
            ready: false,
            node: Some(node.to_owned()),
            way: String::new(),
            hidden: true,
        }
    }

    pub fn is_picture(&self) -> bool {
        self.media_type.starts_with("image/")
    }
}

#[data]
#[derive(Clone)]
pub struct Quote {
    pub event: String,
    pub name: String,
    pub words: String,
    pub carries: bool,
}

#[data]
#[derive(Clone)]
pub struct MessageView {
    pub id: String,
    pub room: String,
    pub cursor: u64,
    pub person: String,
    pub name: String,
    pub at: Timestamp,
    pub kind: String,
    pub about: String,
    pub text: String,
    pub file: Option<FileView>,
    pub edited: bool,
    pub mine: bool,
    pub to_me: bool,
    pub key: String,
    pub thread: Option<String>,
    pub replies: u32,
    pub quote: Option<Quote>,
    pub reactions: Vec<ReactionView>,
    pub saved: bool,
    pub pinned: bool,
    pub level: String,
    pub poll: Option<PollView>,
    pub origin: Option<OriginView>,
    pub sealed: Option<String>,
    pub change: Option<Change>,
}

#[derive(Default)]
pub struct Around {
    pub me: String,
    pub names: HashMap<String, String>,
    pub saved: HashSet<String>,
    pub pinned: Vec<String>,
    pub levels: HashMap<String, String>,
    pub polls: HashMap<String, PollView>,
    pub origins: HashMap<String, OriginView>,
    pub quoted: HashMap<String, Quote>,
}

impl Around {
    pub fn knowing(mut self, members: &[Member]) -> Self {
        for member in members {
            self.names
                .insert(member.person.clone(), member.name.clone());
        }
        self
    }
}

fn happened(entry: &Entry) -> (&'static str, String) {
    let own = entry.whom.as_deref() == Some(entry.person.as_str());
    match (entry.kind.as_str(), entry.text.as_str()) {
        ("named", name) => ("renamed", name.to_owned()),
        ("topic", topic) => ("topic", topic.to_owned()),
        ("sealed", _) => ("sealed", String::new()),
        ("member", "join") => ("joined", String::new()),
        ("member", "invite") => ("invited", entry.whom_name.clone()),
        ("member", "leave") if own => ("left", String::new()),
        ("member", "leave") => ("removed", entry.whom_name.clone()),
        _ => ("other", String::new()),
    }
}

fn kind_of(entry: &Entry) -> &'static str {
    match &entry.file {
        _ if entry.redacted => "deleted",
        _ if entry.kind == "encrypted" => "encrypted",
        Some(blob) if blob.media_type.starts_with("image/") => "image",
        Some(_) => "file",
        None if entry.node.is_some() => "file",
        None if entry.kind == "emote" => "emote",
        None => "text",
    }
}

fn file_of(blob: &Blob) -> FileView {
    FileView {
        address: blob.id.clone(),
        name: blob.name.clone(),
        media_type: blob.media_type.clone(),
        size: blob.size,
        ready: false,
        node: None,
        way: String::new(),
        hidden: false,
    }
}

fn reactions(entry: &Entry, around: &Around) -> Vec<ReactionView> {
    let named = |person: &String| {
        around
            .names
            .get(person)
            .cloned()
            .unwrap_or_else(|| person.clone())
    };
    entry
        .reactions
        .iter()
        .map(|reaction| ReactionView {
            key: reaction.key.clone(),
            count: reaction.count,
            names: reaction.people.iter().map(named).collect(),
            mine: reaction.mine.clone(),
        })
        .collect()
}

pub fn shown(entry: Entry, around: &Around) -> MessageView {
    let is_said = entry.is_message() || entry.kind == "encrypted";
    let (kind, about) = if is_said {
        (kind_of(&entry), String::new())
    } else {
        happened(&entry)
    };
    let quote = match (&entry.reply_to, &entry.thread) {
        (Some(answered), thread) if thread.as_ref() != Some(answered) => {
            around.quoted.get(answered).cloned()
        }
        _ => None,
    };
    let is_there = !entry.redacted;
    MessageView {
        poll: around.polls.get(&entry.id).filter(|_| is_there).cloned(),
        origin: around.origins.get(&entry.id).filter(|_| is_there).cloned(),
        kind: kind.to_owned(),
        about,
        mine: entry.person == around.me,
        to_me: entry.to_me,
        reactions: reactions(&entry, around),
        saved: around.saved.contains(&entry.id),
        pinned: around.pinned.contains(&entry.id),
        level: around
            .levels
            .get(&entry.id)
            .filter(|_| !entry.redacted)
            .cloned()
            .unwrap_or_default(),
        sealed: entry.sealed().map(str::to_owned),
        change: entry.change.clone(),
        text: entry.text().to_owned(),
        file: match &entry.node {
            Some(node) => Some(FileView::hidden(node)),
            None => entry.file.as_ref().map(file_of),
        },
        key: entry.key.unwrap_or_default(),
        name: entry.sender_name,
        room: entry.room,
        cursor: entry.cursor,
        at: entry.at,
        edited: entry.edited,
        thread: entry.thread,
        replies: entry.replies,
        id: entry.id,
        person: entry.person,
        quote,
    }
}

pub fn quote_of(entry: &Entry) -> Quote {
    Quote {
        event: entry.id.clone(),
        name: entry.sender_name.clone(),
        carries: !entry.redacted && entry.node.is_some(),
        words: if entry.redacted {
            String::new()
        } else {
            shortened(entry.text(), 140)
        },
    }
}

pub fn around(caller: &Caller, details: &Details) -> Result<Around> {
    let room = details.room.id.as_str();
    let pinned = Pin::query()
        .filter(Pin::ROOM.eq(room))
        .order_by_desc("id")
        .all()?
        .into_iter()
        .map(|pin| pin.event)
        .collect();
    let known = Around {
        me: caller.id.clone(),
        saved: saved_events(&caller.id, Some(room))?,
        pinned,
        levels: urgency::of_room(room)?,
        origins: origins::of_room(caller, room)?,
        ..Around::default()
    }
    .knowing(&details.members);
    Ok(Around {
        polls: polls::of_room(&caller.id, room, &known.names)?,
        ..known
    })
}
