use std::collections::{HashMap, HashSet};

use crate::messenger::{Entry, Member};
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::context::shortened;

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
}

#[data]
#[derive(Clone)]
pub struct Quote {
    pub event: String,
    pub name: String,
    pub words: String,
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
}

#[derive(Default)]
pub struct Around {
    pub me: String,
    pub my_name: String,
    pub names: HashMap<String, String>,
    pub addresses: HashMap<String, String>,
    pub saved: HashSet<String>,
    pub pinned: HashSet<String>,
    pub levels: HashMap<String, String>,
    pub quoted: HashMap<String, Quote>,
}

impl Around {
    pub fn knowing(mut self, members: &[Member]) -> Self {
        for member in members {
            self.addresses
                .insert(member.address.clone(), member.name.clone());
            if let Some(person) = &member.person {
                self.names.insert(person.clone(), member.name.clone());
            }
        }
        self
    }

    fn name_at(&self, address: &str) -> String {
        let local = address.trim_start_matches('@').split(':').next();
        self.addresses
            .get(address)
            .cloned()
            .unwrap_or_else(|| local.unwrap_or_default().to_owned())
    }
}

fn field<'a>(content: &'a Value, path: &str) -> &'a str {
    content
        .pointer(path)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

fn file_of(content: &Value) -> Option<FileView> {
    let address = field(content, "/url");
    if address.is_empty() {
        return None;
    }
    let named = field(content, "/filename");
    Some(FileView {
        address: address.to_owned(),
        name: if named.is_empty() {
            field(content, "/body").to_owned()
        } else {
            named.to_owned()
        },
        media_type: field(content, "/info/mimetype").to_owned(),
        size: content
            .pointer("/info/size")
            .and_then(Value::as_u64)
            .unwrap_or_default(),
        ready: false,
    })
}

fn happened(entry: &Entry, content: &Value, around: &Around) -> (&'static str, String) {
    let address = entry.state_key.as_deref().unwrap_or_default();
    let own = address == entry.sender;
    match entry.kind.as_str() {
        "m.room.name" => ("renamed", field(content, "/name").to_owned()),
        "m.room.topic" => ("topic", field(content, "/topic").to_owned()),
        "m.room.member" => match field(content, "/membership") {
            "join" => ("joined", String::new()),
            "invite" => ("invited", around.name_at(address)),
            "leave" if own => ("left", String::new()),
            "leave" => ("removed", around.name_at(address)),
            "ban" => ("banned", around.name_at(address)),
            _ => ("other", String::new()),
        },
        _ => ("other", String::new()),
    }
}

fn kind_of(entry: &Entry, content: &Value) -> &'static str {
    if entry.redacted {
        return "deleted";
    }
    if entry.encrypted || entry.kind == "m.room.encrypted" {
        return "encrypted";
    }
    match field(content, "/msgtype") {
        "m.emote" => "emote",
        "m.image" => "image",
        "m.video" | "m.audio" | "m.file" => "file",
        _ => "text",
    }
}

fn mentions(content: &Value, text: &str, around: &Around) -> bool {
    let people = content
        .pointer("/m.mentions/user_ids")
        .and_then(Value::as_array);
    let named = people.is_some_and(|all| {
        all.iter().filter_map(Value::as_str).any(|address| {
            around
                .names
                .get(&around.me)
                .is_some_and(|name| around.addresses.get(address) == Some(name))
        })
    });
    named || text.contains(&format!("@{}", around.my_name))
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
    let content = entry.content.clone().unwrap_or(Value::Null);
    let is_said = entry.is_message() || entry.kind == "m.room.encrypted";
    let (kind, about) = if is_said {
        (kind_of(&entry, &content), String::new())
    } else {
        happened(&entry, &content, around)
    };
    let file = file_of(&content).filter(|_| matches!(kind, "image" | "file"));
    let said = entry.text();
    let text = match &file {
        Some(file) if file.name == said => String::new(),
        _ if is_said && !entry.redacted => said.to_owned(),
        _ => String::new(),
    };
    let person = entry.person.clone().unwrap_or_default();
    let quote = match (&entry.reply_to, &entry.thread) {
        (Some(answered), thread) if thread.as_ref() != Some(answered) => {
            around.quoted.get(answered).cloned()
        }
        _ => None,
    };
    MessageView {
        kind: kind.to_owned(),
        about,
        mine: person == around.me,
        to_me: person != around.me && mentions(&content, &text, around),
        reactions: reactions(&entry, around),
        saved: around.saved.contains(&entry.id),
        pinned: around.pinned.contains(&entry.id),
        level: around.levels.get(&entry.id).cloned().unwrap_or_default(),
        key: entry
            .transaction
            .as_deref()
            .and_then(|own| own.split_once(':'))
            .map(|(_, key)| key.to_owned())
            .unwrap_or_default(),
        name: entry.sender_name,
        room: entry.room,
        cursor: entry.cursor,
        at: entry.at,
        edited: entry.edited,
        thread: entry.thread,
        replies: entry.replies,
        id: entry.id,
        person,
        text,
        file,
        quote,
    }
}

pub fn quote_of(entry: &Entry) -> Quote {
    Quote {
        event: entry.id.clone(),
        name: entry.sender_name.clone(),
        words: if entry.redacted {
            String::new()
        } else {
            shortened(entry.text(), 140)
        },
    }
}
