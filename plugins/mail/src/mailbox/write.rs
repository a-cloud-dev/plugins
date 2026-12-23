use acloud::blobs::Blob;
use acloud::mail::{self, Draft, Selection, Sending};
use acloud::prelude::*;

use super::types::{Contact, Handed, Taken};

const CHOSEN_AT_ONCE: usize = 500;
const ASKED_AT_ONCE: usize = 50;

#[derive(Clone, Default)]
pub struct Marks {
    pub read: Option<bool>,
    pub starred: Option<bool>,
    pub add: Vec<String>,
    pub remove: Vec<String>,
}

fn each(messages: &[String], work: impl Fn(&Selection) -> Result<()>) -> Result<()> {
    for some in messages.chunks(CHOSEN_AT_ONCE) {
        work(&Selection {
            messages: some.to_vec(),
            ..Selection::default()
        })?;
    }
    Ok(())
}

pub fn mark(messages: &[String], marks: &Marks) -> Result<()> {
    let marks = mail::Marks {
        read: marks.read,
        starred: marks.starred,
        add_labels: marks.add.clone(),
        remove_labels: marks.remove.clone(),
    };
    each(messages, |chosen| mail::mark(chosen, &marks))
}

pub fn move_to(messages: &[String], folder: &str) -> Result<()> {
    each(messages, |chosen| mail::move_to(chosen, folder))
}

pub fn remove(messages: &[String]) -> Result<()> {
    each(messages, mail::remove)
}

#[derive(Default)]
pub struct Outbound {
    pub from: String,
    pub to: Vec<Contact>,
    pub cc: Vec<Contact>,
    pub bcc: Vec<Contact>,
    pub subject: String,
    pub text: String,
    pub document: String,
    pub quotes: Option<String>,
    pub answers: Option<String>,
    pub files: Vec<Blob>,
    pub taken: Vec<Taken>,
}

impl Outbound {
    fn draft(&self) -> Draft {
        let people = |all: &[Contact]| {
            all.iter()
                .cloned()
                .map(mail::Address::from)
                .collect::<Vec<_>>()
        };
        let mut draft = Draft::from(self.from.clone())
            .subject(self.subject.clone())
            .text(self.text.clone())
            .document(self.document.clone());
        draft.quotes.clone_from(&self.quotes);
        draft.recipients = people(&self.to);
        draft.copies = people(&self.cc);
        draft.blind_copies = people(&self.bcc);
        draft.in_reply_to.clone_from(&self.answers);
        for one in &self.taken {
            draft = draft.forward(one.message.clone(), one.index);
        }
        for file in &self.files {
            draft = draft.attach(file);
        }
        draft
    }
}

pub struct Post {
    pub key: String,
    pub replaces: Option<String>,
    pub send_at: Option<Timestamp>,
    pub undo_seconds: u32,
}

pub fn save(outbound: &Outbound, key: &str, replaces: Option<&str>) -> Result<String> {
    outbound.draft().save(key, replaces)
}

pub fn send(outbound: &Outbound, post: Post) -> Result<Handed> {
    let options = Sending {
        key: post.key,
        replaces: post.replaces,
        send_at: post.send_at,
        undo_seconds: post.undo_seconds,
    };
    outbound.draft().send_with(&options).map(Handed::from)
}

pub fn cancel(submission: &str) -> Result<()> {
    mail::cancel(submission)
}

pub fn handed(ids: &[String]) -> Result<Vec<Handed>> {
    let mut found = Vec::new();
    for some in ids.chunks(ASKED_AT_ONCE) {
        found.extend(mail::submissions(some)?.into_iter().map(Handed::from));
    }
    Ok(found)
}
