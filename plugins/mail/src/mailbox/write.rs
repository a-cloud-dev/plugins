use std::collections::BTreeSet;

use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::types::{Contact, Handed, Taken};
use super::{identities, number, numbers, person, read};
use crate::language::refuse;
use crate::letter::{self, Enclosed, Letter, Source};
use crate::mime;
use crate::office::{self, Order};
use crate::store::{self, Chosen, Turn, Words};

const CHOSEN_AT_ONCE: usize = 500;
const LARGEST: u64 = 25_100_000;
const MOST_REFERENCES: usize = 20;

#[derive(Clone, Default)]
pub struct Marks {
    pub read: Option<bool>,
    pub starred: Option<bool>,
    pub add: Vec<String>,
    pub remove: Vec<String>,
}

fn each(messages: &[String], work: impl Fn(&Turn, &[i64]) -> Result<()>) -> Result<()> {
    if messages.is_empty() {
        return Ok(());
    }
    let turn = Turn::take(&person()?)?;
    for some in messages.chunks(CHOSEN_AT_ONCE) {
        work(&turn, &numbers(some))?;
    }
    Ok(())
}

pub fn mark(messages: &[String], marks: &Marks) -> Result<()> {
    let marks = store::Marks {
        seen: marks.read,
        flagged: marks.starred,
        words: Words {
            add: marks.add.clone(),
            remove: marks.remove.clone(),
            only: None,
        },
        ..store::Marks::default()
    };
    each(messages, |turn, ids| {
        store::mark(turn, &Chosen::Letters(ids), &marks).map(|_| ())
    })
}

pub fn move_to(messages: &[String], folder: &str) -> Result<()> {
    let to = store::find(&person()?, number(folder)?)?.id.into();
    each(messages, |turn, ids| store::move_letters(turn, ids, to))
}

#[derive(Default)]
pub struct Expelled {
    pub taken: Vec<String>,
    pub gone: Vec<String>,
}

pub fn expel(messages: &[String], folder: &str) -> Result<Expelled> {
    let from = number(folder)?;
    let mut expelled = Expelled::default();
    if messages.is_empty() {
        return Ok(expelled);
    }
    let turn = Turn::take(&person()?)?;
    for some in messages.chunks(CHOSEN_AT_ONCE) {
        let some = store::unlink(&turn, &numbers(some), from)?;
        expelled.taken.extend(some.taken.iter().map(i64::to_string));
        expelled.gone.extend(some.gone.iter().map(i64::to_string));
    }
    Ok(expelled)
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

fn enclosed(outbound: &Outbound) -> Result<Vec<Enclosed>> {
    let mut files = Vec::new();
    for one in &outbound.taken {
        let content = read::content(&one.message)?;
        let index = one.index as usize;
        let parts = mime::bodies(&content.shape).files;
        let part = *parts.get(index).ok_or_else(Error::not_found)?;
        files.push(Enclosed {
            name: mime::file_name(index, part),
            kind: part.kind.clone(),
            id: None,
            source: Source::Part {
                blob: content.blob.clone(),
                part: Box::new(part.clone()),
            },
        });
    }
    files.extend(outbound.files.iter().map(|blob| Enclosed {
        name: blob.name.clone(),
        kind: blob.media_type.clone(),
        id: None,
        source: Source::Blob(blob.clone()),
    }));
    if files.iter().map(|file| file.source.size()).sum::<u64>() > LARGEST {
        return Err(refuse(
            "Attachments are 25 MB at most in one mail.",
            "Anhänge dürfen in einer Mail zusammen höchstens 25 MB groß sein.",
        ));
    }
    Ok(files)
}

fn parents(id: &str) -> Result<(Option<String>, Vec<String>)> {
    let envelope = read::content(id)?.shape.envelope;
    let envelope = envelope.map(|found| *found).unwrap_or_default();
    let mut references = envelope.references;
    references.extend(envelope.id.clone());
    let mut seen = BTreeSet::new();
    references.retain(|one| seen.insert(one.clone()));
    let skipped = references.len().saturating_sub(MOST_REFERENCES);
    Ok((envelope.id, references.split_off(skipped)))
}

impl Outbound {
    fn written(&self) -> Result<(String, Blob)> {
        let mut own = identities()?.into_iter();
        let from = own.find(|one| one.address.eq_ignore_ascii_case(&self.from));
        let from = from.ok_or_else(Error::denied)?;
        let document: Value = acloud::serde_json::from_str(&self.document)?;
        let mut html = letter::html_of(&document)?;
        let mut text = self.text.clone();
        if let Some(original) = &self.quotes {
            let quote = letter::quote(&read::content(original)?)?;
            html += &quote.html;
            text += &quote.text;
        }
        let (parent, references) = match &self.answers {
            Some(id) => parents(id)?,
            None => (None, Vec::new()),
        };
        let blob = letter::write(&Letter {
            message_id: letter::new_id(&from.address),
            from: Contact {
                name: from.name,
                address: from.address.clone(),
            },
            to: self.to.clone(),
            cc: self.cc.clone(),
            bcc: self.bcc.clone(),
            subject: self.subject.clone(),
            text,
            html: Some(html),
            parent,
            references,
            files: enclosed(self)?,
            date: Timestamp::now(),
            is_automatic: false,
        })?;
        Ok((from.address, blob))
    }
}

pub struct Post {
    pub key: String,
    pub replaces: Option<String>,
    pub send_at: Option<Timestamp>,
    pub undo_seconds: u32,
}

pub fn save(outbound: &Outbound, key: &str, replaces: Option<&str>) -> Result<String> {
    let person = person()?;
    let key = format!("draft:{key}");
    if let Some(known) = store::delivered(&person, &key)? {
        return Ok(known.to_string());
    }
    let (_, blob) = outbound.written()?;
    let replaces = replaces.map(number).transpose()?;
    let (letter, _) = office::draft(&Turn::take(&person)?, blob, &key, replaces)?;
    Ok(letter.to_string())
}

pub fn send(outbound: &Outbound, post: Post) -> Result<Handed> {
    let (sender, blob) = outbound.written()?;
    let order = Order {
        key: post.key,
        answers: outbound.answers.as_deref().map(number).transpose()?,
        replaces: post.replaces.as_deref().map(number).transpose()?,
        send_at: post.send_at,
        undo_seconds: post.undo_seconds,
    };
    office::send(&person()?, &sender, blob, &order).map(Handed::from)
}

pub fn cancel(submission: &str) -> Result<()> {
    office::cancel(&person()?, number(submission)?)
}

pub fn handed(ids: &[String]) -> Result<Vec<Handed>> {
    let found = office::parcels(&person()?, &numbers(ids))?;
    Ok(found.into_iter().map(Handed::from).collect())
}
