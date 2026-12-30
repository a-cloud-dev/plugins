use acloud::blobs::Blob;
use acloud::pages;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::doc;
use crate::held;
use crate::language::{refuse, say};
use crate::mailbox::{self, Contact, Folders, Kind, Outbound, Post, Taken};
use crate::outbox;
use crate::people::{Me, is_address};
use crate::prefs;
use crate::tables::Writing;
use crate::unanswered;
use crate::wishes;

pub const MOST_PEOPLE: usize = 100;
const MOST_FILES: usize = 20;

#[data]
#[derive(Clone)]
pub struct Kept {
    pub message: String,
    pub index: u32,
    pub name: String,
    pub size: u64,
}

#[data]
#[derive(Clone, Default)]
pub struct Quote {
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub forward: bool,
    #[serde(default)]
    pub answers: String,
}

#[data]
pub struct Written {
    pub key: String,
    #[serde(default)]
    pub draft: String,
    #[serde(default)]
    pub line: String,
    pub from: String,
    #[serde(default)]
    pub to: Vec<Contact>,
    #[serde(default)]
    pub cc: Vec<Contact>,
    #[serde(default)]
    pub bcc: Vec<Contact>,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub body: Value,
    #[serde(default)]
    pub quote: Quote,
    #[serde(default)]
    pub kept: Vec<Kept>,
    #[serde(default)]
    pub drive: Vec<String>,
    #[serde(default)]
    pub send_at: Option<Timestamp>,
}

#[data]
pub struct Saved {
    pub draft: String,
    pub line: String,
    pub files: Vec<Kept>,
    pub split: bool,
    pub lost: Vec<String>,
}

#[data]
pub struct Sent {
    pub submission: String,
    pub undo_seconds: i32,
    pub send_at: Timestamp,
    pub scheduled: bool,
}

#[data]
pub struct Draft {
    pub draft: String,
    pub line: String,
    pub from: String,
    pub to: Vec<Contact>,
    pub cc: Vec<Contact>,
    pub bcc: Vec<Contact>,
    pub subject: String,
    pub body: Value,
    pub quote: Quote,
    pub files: Vec<Kept>,
    pub talk: String,
}

fn whole(written: &Written) -> Result<Value> {
    let quote = &written.quote;
    if quote.message.is_empty() || !quote.forward {
        return Ok(written.body.clone());
    }
    let letter = mailbox::letter(&quote.message)?;
    let title = say("Forwarded message", "Weitergeleitete Nachricht");
    let names = [say("Subject", "Betreff"), say("To", "An"), "Cc"];
    Ok(doc::forwarding(&written.body, &letter, title, names))
}

fn named(id: &str) -> Option<String> {
    (!id.is_empty()).then(|| id.to_owned())
}

fn drive(ids: &[String]) -> Result<Vec<Blob>> {
    ids.iter()
        .map(|id| acloud::files::get(id)?.open())
        .collect()
}

fn outbound(written: &Written) -> Result<(Outbound, Vec<Kept>)> {
    let mut files = pages::files();
    files.extend(drive(&written.drive)?);
    if files.len() + written.kept.len() > MOST_FILES {
        return Err(refuse(
            "A message has 20 attachments at most.",
            "Eine Nachricht hat höchstens 20 Anhänge.",
        ));
    }
    let body = whole(written)?;
    let mut listed = written.kept.clone();
    listed.extend(files.iter().map(|file| Kept {
        message: String::new(),
        index: 0,
        name: file.name.clone(),
        size: file.size,
    }));
    let outbound = Outbound {
        from: written.from.clone(),
        to: written.to.clone(),
        cc: written.cc.clone(),
        bcc: written.bcc.clone(),
        subject: written.subject.trim().to_owned(),
        text: doc::text(&body),
        document: body.to_string(),
        quotes: named(&written.quote.message),
        answers: named(&written.quote.answers),
        files,
        taken: written
            .kept
            .iter()
            .map(|one| Taken {
                message: one.message.clone(),
                index: one.index,
            })
            .collect(),
    };
    Ok((outbound, listed))
}

pub fn save(person: &str, mut written: Written) -> Result<Saved> {
    let reached = held::reach(person, &mut written)?;
    let (outbound, mut listed) = outbound(&written)?;
    let replaces = (!written.draft.is_empty()).then_some(written.draft.as_str());
    let draft = mailbox::save(&outbound, &written.key, replaces)?;
    for (index, file) in listed.iter_mut().enumerate() {
        file.message.clone_from(&draft);
        file.index = u32::try_from(index).unwrap_or(0);
    }
    let line = written.line.clone();
    held::remember(person, written, &draft, None)?;
    Ok(Saved {
        draft,
        line,
        files: listed,
        split: reached.split,
        lost: reached.lost,
    })
}

fn check(written: &Written) -> Result<()> {
    let everyone = written.to.iter().chain(&written.cc).chain(&written.bcc);
    let everyone: Vec<&Contact> = everyone.collect();
    if everyone.is_empty() {
        return Err(refuse(
            "Add at least one recipient.",
            "Füge mindestens einen Empfänger hinzu.",
        ));
    }
    if everyone.len() > MOST_PEOPLE {
        return Err(refuse(
            "A message has 100 recipients at most.",
            "Eine Nachricht hat höchstens 100 Empfänger.",
        ));
    }
    let wrong = everyone.iter().find(|one| !is_address(&one.address));
    match wrong {
        Some(one) => Err(Error::invalid(match crate::language::german() {
            true => format!("„{}“ ist keine E-Mail-Adresse.", one.address),
            false => format!("“{}” is not an email address.", one.address),
        })),
        None => Ok(()),
    }
}

pub fn send(person: &str, mut written: Written) -> Result<Sent> {
    check(&written)?;
    let reached = held::reach(person, &mut written)?;
    if let Some(name) = reached.lost.first() {
        return Err(Error::invalid(match crate::language::german() {
            true => format!("„{name}“ ist nicht mehr da. Hänge die Datei neu an."),
            false => format!("“{name}” is no longer there. Attach it again."),
        }));
    }
    let undo_seconds = prefs::load(person)?.undo_seconds;
    let (outbound, _) = outbound(&written)?;
    let scheduled = written.send_at.is_some();
    let post = Post {
        key: written.key.clone(),
        replaces: (!written.draft.is_empty()).then(|| written.draft.clone()),
        send_at: written.send_at,
        undo_seconds: u32::try_from(undo_seconds).unwrap_or(0),
    };
    let handed = mailbox::send(&outbound, post)?;
    outbox::record(person, &handed, scheduled)?;
    if let Some(draft) = &handed.draft {
        unanswered::remember(person, draft, &doc::text(&written.body))?;
        held::remember(
            person,
            written,
            draft,
            Some(outbox::gone_at(handed.send_at)),
        )?;
    }
    Ok(Sent {
        submission: handed.id,
        undo_seconds,
        send_at: handed.send_at,
        scheduled,
    })
}

pub fn open(me: &Me, id: &str) -> Result<Draft> {
    let letter = mailbox::letter(id)?;
    let held = held::of(&me.id, id)?;
    let line = held.as_ref().map(|held| held.line.clone());
    let (body, quote) = match held {
        Some(held) => {
            let quote = acloud::serde_json::from_value(held.quote.0).unwrap_or_default();
            (held.body.0, quote)
        }
        None => (doc::from_text(&letter.text), Quote::default()),
    };
    let files = letter.parts.iter().map(|part| Kept {
        message: id.to_owned(),
        index: part.index,
        name: part.name.clone(),
        size: part.size,
    });
    Ok(Draft {
        draft: id.to_owned(),
        line: line.unwrap_or_default(),
        from: letter.from.address,
        to: letter.to,
        cc: letter.cc,
        bcc: letter.bcc,
        subject: letter.head.subject,
        body,
        quote,
        files: files.collect(),
        talk: letter.head.talk,
    })
}

pub fn discard(me: &Me, folders: &Folders, id: &str) -> Result<()> {
    let Some(letter) = mailbox::still(id)? else {
        return Ok(());
    };
    if !letter.head.draft {
        return Err(Error::not_found());
    }
    if let Some(held) = held::of(&me.id, id)? {
        Writing {
            gone_at: Some(outbox::gone_at(Timestamp::now())),
            ..held
        }
        .update()?;
    }
    mailbox::move_to(&[id.to_owned()], folders.of(Kind::Trash)?)?;
    wishes::placed(&me.id, &[id.to_owned()])
}
