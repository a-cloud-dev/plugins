use acloud::prelude::*;

use crate::mime::{self, Who};
use crate::office;
use crate::proof::Proof;
use crate::store::tables::{Enclosed, Parcel, Reached, Shelf};
use crate::store::{self, Content, Found};

#[data]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Inbox,
    Drafts,
    Sent,
    Archive,
    Spam,
    Trash,
    Folder,
}

impl From<&str> for Kind {
    fn from(kind: &str) -> Self {
        match kind {
            store::INBOX => Self::Inbox,
            store::DRAFTS => Self::Drafts,
            store::SENT => Self::Sent,
            store::ARCHIVE => Self::Archive,
            store::JUNK => Self::Spam,
            store::TRASH => Self::Trash,
            _ => Self::Folder,
        }
    }
}

#[data]
#[derive(Clone)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub total: u64,
    pub unread: u64,
}

fn amount(count: i64) -> u64 {
    u64::try_from(count).unwrap_or(0)
}

impl From<Shelf> for Folder {
    fn from(found: Shelf) -> Self {
        Self {
            id: found.id.to_string(),
            kind: found.kind.as_str().into(),
            name: found.name,
            total: amount(found.total),
            unread: amount(found.unread),
        }
    }
}

#[data]
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Contact {
    #[serde(default)]
    pub name: String,
    pub address: String,
}

#[data]
pub struct Group {
    pub id: String,
    pub count: usize,
}

#[data]
pub struct Suggested {
    pub name: String,
    pub address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<Group>,
}

impl From<Contact> for Suggested {
    fn from(one: Contact) -> Self {
        Self {
            name: one.name,
            address: one.address,
            group: None,
        }
    }
}

impl From<Who> for Contact {
    fn from(found: Who) -> Self {
        Self {
            name: found.name,
            address: found.address,
        }
    }
}

pub struct TalkPage {
    pub talks: Vec<String>,
    pub places: Vec<String>,
    pub next: Option<String>,
}

#[derive(Clone)]
pub struct Head {
    pub id: String,
    pub talk: String,
    pub folders: Vec<String>,
    pub subject: String,
    pub sender: String,
    pub address: String,
    pub recipients: String,
    pub copies: String,
    pub labels: Vec<String>,
    pub read: bool,
    pub starred: bool,
    pub draft: bool,
    pub handed: bool,
    pub preview: String,
    pub files: bool,
    pub enclosed: Vec<Enclosed>,
    pub way_out: String,
    pub size: u64,
    pub at: Timestamp,
}

impl From<Found> for Head {
    fn from(found: Found) -> Self {
        Self {
            id: found.id.to_string(),
            talk: found.talk.to_string(),
            folders: found.folders.iter().map(i64::to_string).collect(),
            subject: found.subject,
            sender: found.sender,
            address: found.address,
            recipients: found.recipients,
            copies: found.copies,
            labels: found.keywords,
            read: found.seen,
            starred: found.flagged,
            draft: found.draft,
            handed: found.handed,
            preview: found.preview,
            files: found.files,
            enclosed: found.enclosed,
            way_out: found.way_out,
            size: amount(found.size),
            at: Timestamp::from_unix_micros(found.at),
        }
    }
}

impl Head {
    pub fn is_in(&self, folder: &str) -> bool {
        self.folders.iter().any(|one| one == folder)
    }
}

#[derive(Clone)]
pub struct Part {
    pub index: u32,
    pub name: String,
    pub media_type: String,
    pub size: u64,
}

pub struct Letter {
    pub head: Head,
    pub message_id: Option<String>,
    pub from: Contact,
    pub reply_to: Vec<Contact>,
    pub to: Vec<Contact>,
    pub cc: Vec<Contact>,
    pub bcc: Vec<Contact>,
    pub text: String,
    pub parts: Vec<Part>,
    pub way_out: Option<String>,
    pub mail_out: Option<String>,
    pub leaves_at_once: bool,
    pub proof: Option<Proof>,
}

impl Letter {
    pub fn of(head: Head, content: Content, text: String) -> Self {
        let files = mime::bodies(&content.shape).files;
        let parts = files.into_iter().enumerate().map(|(index, part)| Part {
            index: u32::try_from(index).unwrap_or(u32::MAX),
            name: mime::file_name(index, part),
            media_type: part.kind.clone(),
            size: part.unpacked_size(),
        });
        let parts = parts.collect();
        let envelope = content.shape.envelope.map(|found| *found);
        let envelope = envelope.unwrap_or_default();
        let people = |all: Vec<Who>| all.into_iter().map(Contact::from).collect();
        Self {
            from: envelope.from.into_iter().next().unwrap_or_default().into(),
            message_id: envelope.id,
            reply_to: people(envelope.reply_to),
            to: people(envelope.to),
            cc: people(envelope.cc),
            bcc: people(envelope.bcc),
            way_out: envelope.way_out,
            mail_out: envelope.mail_out,
            leaves_at_once: envelope.leaves_at_once,
            proof: content.proof,
            text,
            parts,
            head,
        }
    }
}

#[data]
#[derive(Clone)]
pub struct Identity {
    pub address: String,
    pub name: String,
    pub default: bool,
}

#[data]
#[derive(Clone, PartialEq, Eq)]
pub struct Taken {
    pub message: String,
    pub index: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fate {
    Waiting,
    Leaving,
    Sent,
    Failed,
    Unsure,
}

pub struct Handed {
    pub id: String,
    pub fate: Fate,
    pub send_at: Timestamp,
    pub subject: String,
    pub people: Vec<Reached>,
    pub error: String,
    pub draft: Option<String>,
}

impl From<Parcel> for Handed {
    fn from(found: Parcel) -> Self {
        Self {
            id: found.id.to_string(),
            fate: match found.state.as_str() {
                office::WAITING => Fate::Waiting,
                office::SENT => Fate::Sent,
                office::FAILED => Fate::Failed,
                office::UNSURE => Fate::Unsure,
                _ => Fate::Leaving,
            },
            send_at: found.send_at,
            subject: found.subject,
            people: found.people.0,
            error: found.error,
            draft: Some(found.letter.to_string()),
        }
    }
}
