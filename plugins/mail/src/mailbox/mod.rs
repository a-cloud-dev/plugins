mod delivery;
mod types;
mod write;

use acloud::blobs::Blob;
use acloud::mail::{self, Query};
use acloud::prelude::*;

pub use delivery::{
    Absence, Act, Look, Rule, absence, rules, set_absence, set_rules, set_signature, signature,
};
pub use types::{
    Contact, Fate, Folder, Handed, Head, Identity, Kind, Letter, Part, Taken, TalkPage,
};
pub use write::{Marks, Outbound, Post, cancel, handed, mark, move_to, remove, save, send};

pub const TALKS_AT_ONCE: usize = 50;
pub const LETTERS_AT_ONCE: usize = 20;

#[derive(Clone, Default)]
pub struct Narrow {
    pub folder: Option<String>,
    pub text: String,
    pub label: String,
    pub unread: bool,
    pub starred: bool,
}

#[derive(Clone)]
pub struct Folders(pub Vec<Folder>);

impl Folders {
    pub fn load() -> Result<Self> {
        let found = mail::mailboxes()?;
        Ok(Self(found.into_iter().map(Folder::from).collect()))
    }

    pub fn of(&self, kind: Kind) -> Result<&str> {
        let mut all = self.0.iter();
        let found = all.find(|folder| folder.kind == kind);
        found
            .map(|folder| folder.id.as_str())
            .ok_or_else(Error::not_found)
    }

    pub fn get(&self, id: &str) -> Option<&Folder> {
        self.0.iter().find(|folder| folder.id == id)
    }
}

pub fn create_folder(name: &str) -> Result<Folder> {
    mail::create_mailbox(name).map(Folder::from)
}

pub fn rename_folder(id: &str, name: &str) -> Result<()> {
    mail::rename_mailbox(id, name)
}

pub fn delete_folder(id: &str) -> Result<()> {
    mail::delete_mailbox(id)
}

pub fn keywords() -> Result<Vec<String>> {
    mail::labels()
}

pub fn talks(narrow: &Narrow, after: Option<&str>, limit: u32) -> Result<TalkPage> {
    let query = Query {
        mailbox: narrow.folder.clone(),
        text: narrow.text.clone(),
        label: narrow.label.clone(),
        unread: narrow.unread,
        starred: narrow.starred,
    };
    let page = mail::threads(&query, after, limit)?;
    Ok(TalkPage {
        talks: page.items.into_iter().map(|talk| talk.id).collect(),
        next: page.next,
    })
}

pub fn heads(talks: &[String]) -> Result<Vec<Head>> {
    let mut found = Vec::new();
    for some in talks.chunks(TALKS_AT_ONCE) {
        found.extend(mail::headers(some)?.into_iter().map(Head::from));
    }
    Ok(found)
}

pub fn letters(ids: &[String]) -> Result<Vec<Letter>> {
    let mut found = Vec::new();
    for some in ids.chunks(LETTERS_AT_ONCE) {
        found.extend(mail::messages(some)?.into_iter().map(Letter::from));
    }
    Ok(found)
}

pub fn letter(id: &str) -> Result<Letter> {
    let mut found = mail::messages(&[id.to_owned()])?;
    found.pop().map(Letter::from).ok_or_else(Error::not_found)
}

pub fn still(id: &str) -> Result<Option<Letter>> {
    match letter(id) {
        Err(error) if error.kind() == acloud::ErrorKind::NotFound => Ok(None),
        found => found.map(Some),
    }
}

pub fn part(message: &str, index: u32) -> Result<Blob> {
    mail::attachment(message, index)
}

pub fn drawn(message: &str) -> Result<String> {
    Ok(mail::display(message)?.blocks)
}

pub fn source(message: &str) -> Result<Blob> {
    mail::source(message)
}

pub fn recent(text: &str, limit: u32) -> Result<Vec<Contact>> {
    let found = mail::recent_people(text, limit)?;
    Ok(found.into_iter().map(Contact::from).collect())
}

pub fn identities() -> Result<Vec<Identity>> {
    let found = mail::identities()?.into_iter().map(|one| Identity {
        address: one.address,
        name: one.name,
        default: one.default,
    });
    Ok(found.collect())
}

pub struct News {
    pub token: String,
    pub talks: Vec<String>,
    pub more: bool,
}

pub fn news(token: &str, limit: u32) -> Result<News> {
    let token = (!token.is_empty()).then_some(token);
    let found = mail::changes(token, limit)?;
    let mut talks: Vec<String> = Vec::new();
    for change in found.threads {
        if !change.gone && !talks.contains(&change.thread) {
            talks.push(change.thread);
        }
    }
    Ok(News {
        token: found.token,
        talks,
        more: found.more,
    })
}
