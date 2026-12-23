use acloud::mail;
use acloud::prelude::*;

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

impl From<mail::Purpose> for Kind {
    fn from(purpose: mail::Purpose) -> Self {
        match purpose {
            mail::Purpose::Inbox => Self::Inbox,
            mail::Purpose::Drafts => Self::Drafts,
            mail::Purpose::Sent => Self::Sent,
            mail::Purpose::Archive => Self::Archive,
            mail::Purpose::Junk => Self::Spam,
            mail::Purpose::Trash => Self::Trash,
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

impl From<mail::Mailbox> for Folder {
    fn from(found: mail::Mailbox) -> Self {
        Self {
            id: found.id,
            name: found.name,
            kind: found.purpose.into(),
            total: found.total,
            unread: found.unread,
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

impl From<mail::Address> for Contact {
    fn from(found: mail::Address) -> Self {
        Self {
            name: found.name,
            address: found.address,
        }
    }
}

impl From<Contact> for mail::Address {
    fn from(person: Contact) -> Self {
        Self::named(person.name, person.address)
    }
}

pub struct TalkPage {
    pub talks: Vec<String>,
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
    pub preview: String,
    pub files: bool,
    pub size: u64,
    pub at: Timestamp,
}

impl From<mail::Header> for Head {
    fn from(found: mail::Header) -> Self {
        Self {
            id: found.id,
            talk: found.thread,
            folders: found.mailboxes,
            subject: found.subject,
            sender: found.sender,
            address: found.sender_address,
            recipients: found.recipients,
            copies: found.copies,
            labels: found.labels,
            read: found.read,
            starred: found.starred,
            draft: found.draft,
            preview: found.preview,
            files: found.has_attachments,
            size: found.size,
            at: found.at,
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
    pub html: Option<String>,
    pub parts: Vec<Part>,
    pub cut: bool,
}

impl From<mail::Message> for Letter {
    fn from(found: mail::Message) -> Self {
        let head = Head::from(found.header);
        let from = found.author.map_or_else(
            || Contact {
                name: head.sender.clone(),
                address: head.address.clone(),
            },
            Contact::from,
        );
        let people = |all: Vec<mail::Address>| all.into_iter().map(Contact::from).collect();
        let parts = found.parts.into_iter().map(|part| Part {
            index: part.index,
            name: part.name,
            media_type: part.media_type,
            size: part.size,
        });
        Self {
            from,
            message_id: found.message_id,
            reply_to: people(found.reply_to),
            to: people(found.recipients),
            cc: people(found.copies),
            bcc: people(found.blind_copies),
            text: found.text,
            html: found.html,
            parts: parts.collect(),
            cut: found.truncated,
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

pub struct Reached {
    pub address: String,
    pub status: String,
    pub detail: String,
}

impl From<mail::Submission> for Handed {
    fn from(found: mail::Submission) -> Self {
        let people = found.recipients.into_iter().map(|one| Reached {
            address: one.address,
            status: one.status,
            detail: one.detail,
        });
        Self {
            id: found.id,
            fate: match found.state {
                mail::State::Waiting => Fate::Waiting,
                mail::State::Sent => Fate::Sent,
                mail::State::Failed => Fate::Failed,
                _ => Fate::Leaving,
            },
            send_at: found.send_at,
            subject: found.subject,
            people: people.collect(),
            error: found.error,
            draft: found.draft,
        }
    }
}
