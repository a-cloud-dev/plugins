use std::collections::HashSet;

use acloud::prelude::*;

use crate::connected;
use crate::held;
use crate::language::{refuse, say};
use crate::listing::{Listing, Row};
use crate::mailbox::{self, Fate, Handed};
use crate::office;
use crate::people;
use crate::posting;
use crate::refusals;
use crate::tables::{Connected, NewOutgoing, Outgoing};

const KEPT: i64 = 86_400;

#[data]
#[serde(rename_all = "snake_case")]
pub enum Hitch {
    Undelivered,
    Unsent,
    Unsure,
}

#[data]
pub struct Trouble {
    pub id: Id,
    pub mailbox: Option<i64>,
    pub from: String,
    pub kind: Hitch,
    pub subject: String,
    pub people: Vec<String>,
    pub reason: String,
    pub details: String,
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

fn explained(reason: &str) -> (String, String) {
    let text = match reason {
        office::TOO_MANY => say(
            "You can write to 2,000 people outside in one day. Send this message tomorrow.",
            "Nach außen kannst du an einem Tag 2.000 Leuten schreiben. Schick diese Nachricht morgen.",
        ),
        office::UNKNOWN => say(
            "Nobody here has this address.",
            "Diese Adresse hat hier niemand.",
        ),
        office::OFF => say(
            "Your administrator has switched off mailboxes at other providers.",
            "Deine Administration hat Postfächer bei anderen Anbietern abgeschaltet.",
        ),
        office::PASSWORD => say(
            "Your provider did not accept the password. Enter it again in the settings under Accounts.",
            "Dein Anbieter hat das Passwort nicht angenommen. Gib es in den Einstellungen unter Konten neu ein.",
        ),
        office::NO_WAY => say(
            "Your provider offers no safe way to send from here.",
            "Dein Anbieter bietet keinen sicheren Weg, von hier zu senden.",
        ),
        office::UNREACHED => say(
            "Your provider could not be reached for two hours.",
            "Dein Anbieter war zwei Stunden lang nicht erreichbar.",
        ),
        "" => "",
        reason => {
            let refusal = refusals::read(reason);
            return (refusal.plain(), refusal.said.to_owned());
        }
    };
    (text.to_owned(), String::new())
}

fn trouble(row: &Outgoing, one: &Handed, from: Option<&Connected>) -> Option<Trouble> {
    let kind = match (one.fate, from) {
        (Fate::Unsure, _) => Hitch::Unsure,
        (Fate::Failed, Some(_)) => Hitch::Unsent,
        (Fate::Failed, None) => Hitch::Undelivered,
        _ => return None,
    };
    let failed = one.people.iter().filter(|one| one.status == office::FAILED);
    let detail = one.people.iter().map(|one| one.detail.as_str());
    let mut reasons = std::iter::once(one.error.as_str()).chain(detail);
    let reason = reasons.find(|reason| !reason.is_empty());
    let (reason, details) = explained(reason.unwrap_or_default());
    Some(Trouble {
        id: row.id,
        mailbox: from.map(|row| row.id.into()),
        from: from.map_or_else(String::new, |row| row.address.clone()),
        kind,
        subject: one.subject.clone(),
        people: failed.map(|one| one.address.clone()).collect(),
        reason,
        details,
    })
}

fn of_one(past: &[Outgoing], from: Option<&Connected>) -> Result<Vec<Trouble>> {
    if past.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<String> = past.iter().map(|row| row.submission.clone()).collect();
    let found = mailbox::handed(&ids)?;
    let mut troubles = Vec::new();
    for row in past {
        match found.iter().find(|one| one.id == row.submission) {
            Some(one) => troubles.extend(trouble(row, one, from)),
            None => Outgoing::delete(row.id)?,
        }
    }
    Ok(troubles)
}

pub fn settle(person: &str, outbox: &Outbox) -> Result<Vec<Trouble>> {
    let own = connected::of(person)?;
    let mut troubles = of_one(&outbox.past, own.as_ref())?;
    if own.is_none() {
        for row in connected::all(person)? {
            let owner = connected::owner(row.id);
            let past = Outbox::load(&owner)?.past;
            troubles.extend(mailbox::on_behalf_of(&owner, || of_one(&past, Some(&row)))?);
        }
    }
    Ok(troubles)
}

fn found(person: &str, id: Id) -> Result<Outgoing> {
    let row = Outgoing::find(id)?.ok_or_else(Error::not_found)?;
    let is_own = row.person == person
        || connected::of(&row.person)?.is_some_and(|mailbox| mailbox.person == person);
    is_own.then_some(row).ok_or_else(Error::not_found)
}

fn parcel(row: &Outgoing) -> Result<Id> {
    row.submission.parse().map_err(|_| Error::not_found())
}

pub fn dismiss(person: &str, id: Id) -> Result<()> {
    let row = found(person, id)?;
    if connected::is_connected(&row.person) {
        posting::leave_it(parcel(&row)?)?;
    }
    Outgoing::delete(row.id)
}

pub fn again(person: &str, id: Id) -> Result<()> {
    let row = found(person, id)?;
    posting::again(&row.person, parcel(&row)?)
}

pub fn cancel(person: &str, submission: &str) -> Result<String> {
    let row = of(person).filter(Outgoing::SUBMISSION.eq(submission.to_owned()));
    let row = row.first()?.ok_or_else(Error::not_found)?;
    let draft = row.draft.clone();
    held::hold_on(person, &draft)?;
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
