use acloud::blobs::Blob;
use acloud::prelude::*;

#[data]
#[derive(Clone)]
pub struct Reaction {
    pub key: String,
    pub count: u32,
    pub people: Vec<String>,
    pub mine: Option<String>,
}

#[data]
#[derive(Clone)]
pub struct Given {
    pub key: String,
    pub person: String,
    pub event: String,
}

#[data]
#[derive(Clone)]
pub struct Change {
    pub id: String,
    pub cursor: u64,
    pub at: u64,
    pub sealed: String,
}

#[data]
#[derive(Clone)]
pub struct Entry {
    pub id: String,
    pub room: String,
    #[serde(skip)]
    pub cursor: u64,
    pub person: String,
    pub sender_name: String,
    pub kind: String,
    pub whom: Option<String>,
    pub whom_name: String,
    pub text: String,
    pub file: Option<Blob>,
    pub node: Option<String>,
    pub change: Option<Change>,
    pub edited: bool,
    pub redacted: bool,
    #[serde(skip, default = "Timestamp::now")]
    pub at: Timestamp,
    pub key: Option<String>,
    pub thread: Option<String>,
    pub reply_to: Option<String>,
    pub replies: u32,
    pub to_me: bool,
    pub given: Vec<Given>,
    #[serde(skip)]
    pub reactions: Vec<Reaction>,
}

impl Entry {
    pub fn is_message(&self) -> bool {
        matches!(self.kind.as_str(), "message" | "emote")
    }

    pub fn sealed(&self) -> Option<&str> {
        let is_there = self.kind == "encrypted" && !self.redacted;
        is_there.then_some(self.text.as_str())
    }

    pub fn text(&self) -> &str {
        if self.is_message() { &self.text } else { "" }
    }
}

#[data]
#[derive(Clone)]
pub struct Latest {
    pub id: String,
    pub person: String,
    pub sender_name: String,
    pub text: String,
    pub carries: bool,
    #[serde(skip, default = "Timestamp::now")]
    pub at: Timestamp,
}

#[derive(Clone)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub topic: String,
    pub kind: String,
    pub encrypted: bool,
    pub invited: bool,
    pub unread: u32,
    pub mentions: u32,
    pub latest: Option<Latest>,
}

pub struct RoomPage {
    pub items: Vec<Room>,
    pub next: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Member {
    pub person: String,
    pub name: String,
    pub membership: String,
    pub power: i32,
}

impl Member {
    pub fn is_inside(&self) -> bool {
        self.membership == "join"
    }
}

pub struct Receipt {
    pub person: String,
    pub event: String,
}

pub struct Details {
    pub room: Room,
    pub members: Vec<Member>,
    pub can_send: bool,
    pub can_begin: bool,
    pub can_seal: bool,
    pub led: bool,
    pub can_invite: bool,
    pub can_manage: bool,
    pub notify: Notify,
    pub receipts: Vec<Receipt>,
    pub typing: Vec<String>,
}

pub enum Position {
    Newest,
    Before(String),
    After(String),
    Around(String),
}

pub struct Timeline {
    pub events: Vec<Entry>,
    pub previous: Option<String>,
    pub next: Option<String>,
}

#[derive(Clone)]
pub enum Content {
    Text(String),
    Emote(String),
    File { blob: Blob, caption: String },
    Linked { node: String, caption: String },
    Sealed(String),
}

#[derive(Clone)]
pub struct Message {
    pub room: String,
    pub content: Content,
    pub thread: Option<String>,
    pub reply_to: Option<String>,
    pub mentions: Vec<String>,
    pub key: String,
}

impl Message {
    fn new(room: &str, content: Content, key: String) -> Self {
        Self {
            room: room.to_owned(),
            content,
            thread: None,
            reply_to: None,
            mentions: Vec::new(),
            key,
        }
    }

    pub fn text(room: &str, text: impl Into<String>, key: String) -> Self {
        Self::new(room, Content::Text(text.into()), key)
    }

    pub fn emote(room: &str, text: impl Into<String>, key: String) -> Self {
        Self::new(room, Content::Emote(text.into()), key)
    }

    pub fn file(room: &str, blob: &Blob, caption: impl Into<String>, key: String) -> Self {
        let content = Content::File {
            blob: blob.clone(),
            caption: caption.into(),
        };
        Self::new(room, content, key)
    }

    pub fn linked(room: &str, node: &str, caption: impl Into<String>, key: String) -> Self {
        let content = Content::Linked {
            node: node.to_owned(),
            caption: caption.into(),
        };
        Self::new(room, content, key)
    }

    pub fn sealed(room: &str, content: String, key: String) -> Self {
        Self::new(room, Content::Sealed(content), key)
    }

    pub fn in_thread(mut self, root: String) -> Self {
        self.thread = Some(root);
        self
    }

    pub fn reply_to(mut self, event: String) -> Self {
        self.reply_to = Some(event);
        self
    }

    pub fn mention(mut self, person: String) -> Self {
        self.mentions.push(person);
        self
    }
}

pub struct NewRoom {
    pub name: String,
    pub people: Vec<String>,
    pub direct: bool,
    pub past: bool,
    pub asks: bool,
    pub sealed: bool,
    pub key: String,
}

#[derive(Default)]
pub struct Settings {
    pub name: Option<String>,
    pub topic: Option<String>,
    pub sealed: bool,
    pub led: Option<bool>,
}

pub struct Mark {
    pub room: String,
    pub event: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MembershipChange {
    Add,
    AddWithPast,
    Invite,
    Remove,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Member,
    Moderator,
    Admin,
}

impl Role {
    pub fn power(self) -> i32 {
        match self {
            Self::Member => 0,
            Self::Moderator => 50,
            Self::Admin => 100,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Notify {
    Everything,
    Mentions,
    Nothing,
}

impl Notify {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Everything => "everything",
            Self::Mentions => "mentions",
            Self::Nothing => "nothing",
        }
    }

    pub fn named(name: &str) -> Self {
        match name {
            "mentions" => Self::Mentions,
            "nothing" => Self::Nothing,
            _ => Self::Everything,
        }
    }
}
