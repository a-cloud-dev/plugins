use std::collections::HashSet;

use acloud::prelude::*;

use crate::language::{refuse, say};
use crate::listing::{Listing, Row};
use crate::mailbox::{self, Fate, Handed};
use crate::office;
use crate::people;
use crate::tables::{NewOutgoing, Outgoing, Writing};

const KEPT: i64 = 86_400;

#[data]
pub struct Trouble {
    pub id: Id,
    pub subject: String,
    pub people: Vec<String>,
    pub reason: String,
}

fn of(person: &str) -> acloud::db::Select<Outgoing> {
    Outgoing::query().filter(Outgoing::PERSON.eq(person.to_owned()))
}

pub fn record(person: &str, sent: &Handed, scheduled: bool) -> Result<()> {
    let known = of(person).filter(Outgoing::SUBMISSION.eq(sent.id.clone()));
    if known.first()?.is_some() {
        return Ok(());
    }
    Outgoing::insert(NewOutgoing {
        person: person.to_owned(),
        submission: sent.id.clone(),
        draft: sent.draft.clone().unwrap_or_default(),
        send_at: sent.send_at,
        scheduled,
    })?;
    Ok(())
}

fn row(found: Handed) -> Row {
    let people = found.people.iter();
    Row {
        id: found.draft.clone().unwrap_or_default(),
        message: found.draft.unwrap_or_default(),
        people: people.map(|one| people::shown("", &one.address)).collect(),
        face: found
            .people
            .first()
            .map_or_else(String::new, |one| people::shown("", &one.address)),
        address: found
            .people
            .first()
            .map_or_else(String::new, |one| one.address.clone()),
        to: true,
        drafts: 0,
        subject: found.subject,
        preview: String::new(),
        section: String::new(),
        labels: Vec::new(),
        count: 1,
        unread: false,
        starred: false,
        hits: Vec::new(),
        files: false,
        tiles: Vec::new(),
        further: 0,
        inbox: false,
        muted: false,
        leave: None,
        at: found.send_at,
        until: None,
        submission: found.id,
        trouble: found.error,
    }
}

pub fn listing(person: &str) -> Result<Listing> {
    let waiting = of(person)
        .filter(Outgoing::SCHEDULED.eq(true))
        .filter(Outgoing::SEND_AT.gt(Timestamp::now()))
        .order_by(Outgoing::SEND_AT)
        .all()?;
    let ids: Vec<String> = waiting.into_iter().map(|row| row.submission).collect();
    let mut found = mailbox::handed(&ids)?;
    found.retain(|one| one.fate == Fate::Waiting);
    found.sort_by_key(|one| one.send_at);
    Ok(Listing {
        rows: found.into_iter().map(row).collect(),
        next: None,
        cut: false,
        unsure: false,
    })
}

pub struct Outbox {
    waiting: Vec<Outgoing>,
    past: Vec<Outgoing>,
}

impl Outbox {
    pub fn load(person: &str) -> Result<Self> {
        let now = Timestamp::now();
        let all = of(person).order_by_desc(Outgoing::SEND_AT).all()?;
        let (waiting, past) = all.into_iter().partition(|row| row.send_at > now);
        Ok(Self { waiting, past })
    }

    pub fn scheduled(&self) -> usize {
        self.waiting.iter().filter(|row| row.scheduled).count()
    }

    pub fn drafts(&self) -> HashSet<String> {
        self.waiting.iter().map(|row| row.draft.clone()).collect()
    }
}

pub fn arrived(person: &str) -> Result<Vec<String>> {
    let past = of(person).filter(Outgoing::SEND_AT.le(Timestamp::now()));
    let past = past.all()?;
    let ids: Vec<String> = past.iter().map(|row| row.submission.clone()).collect();
    let mut sent = Vec::new();
    for one in mailbox::handed(&ids)? {
        if one.fate == Fate::Sent {
            let row = past.iter().find(|row| row.submission == one.id);
            row.map_or(Ok(()), |row| Outgoing::delete(row.id))?;
            sent.extend(one.draft);
        }
    }
    Ok(sent)
}

fn explained(reason: &str) -> String {
    let text = match reason {
        office::TOO_MANY => say(
            "You can write to 2,000 people outside in one day. Send this message tomorrow.",
            "Nach außen kannst du an einem Tag 2.000 Leuten schreiben. Schick diese Nachricht morgen.",
        ),
        office::UNKNOWN => say(
            "Nobody here has this address.",
            "Diese Adresse hat hier niemand.",
        ),
        reason => reason,
    };
    text.to_owned()
}

pub fn settle(outbox: &Outbox) -> Result<Vec<Trouble>> {
    let past = &outbox.past;
    if past.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<String> = past.iter().map(|row| row.submission.clone()).collect();
    let found = mailbox::handed(&ids)?;
    let mut troubles = Vec::new();
    for row in past {
        let one = found.iter().find(|one| one.id == row.submission);
        match one {
            Some(one) if one.fate == Fate::Failed => {
                let failed = one.people.iter().filter(|one| one.status == office::FAILED);
                let detail = one.people.iter().map(|one| one.detail.as_str());
                let mut reasons = std::iter::once(one.error.as_str()).chain(detail);
                let reason = reasons.find(|reason| !reason.is_empty());
                troubles.push(Trouble {
                    id: row.id,
                    subject: one.subject.clone(),
                    people: failed.map(|one| one.address.clone()).collect(),
                    reason: explained(reason.unwrap_or_default()),
                });
            }
            Some(_) => {}
            None => Outgoing::delete(row.id)?,
        }
    }
    Ok(troubles)
}

pub fn dismiss(person: &str, id: Id) -> Result<()> {
    let row = of(person).filter(Outgoing::ID.eq(id)).first()?;
    Outgoing::delete(row.ok_or_else(Error::not_found)?.id)
}

pub fn cancel(person: &str, submission: &str) -> Result<String> {
    let row = of(person).filter(Outgoing::SUBMISSION.eq(submission.to_owned()));
    let row = row.first()?.ok_or_else(Error::not_found)?;
    let draft = row.draft.clone();
    let held = Writing::query()
        .filter(Writing::PERSON.eq(person.to_owned()))
        .filter(Writing::MESSAGE.eq(draft.clone()))
        .first()?;
    if let Some(held) = held {
        Writing {
            gone_at: None,
            ..held
        }
        .update()?;
    }
    Outgoing::delete(row.id)?;
    mailbox::cancel(submission).map_err(|error| match error.kind() {
        acloud::ErrorKind::Conflict | acloud::ErrorKind::NotFound => refuse(
            "This message is already on its way.",
            "Diese Nachricht ist schon unterwegs.",
        ),
        _ => error,
    })?;
    Ok(draft)
}

pub fn gone_at(send_at: Timestamp) -> Timestamp {
    Timestamp::from_unix_seconds(send_at.unix_seconds() + KEPT)
}
