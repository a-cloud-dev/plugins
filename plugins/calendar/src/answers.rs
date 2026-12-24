use std::collections::{BTreeMap, BTreeSet};

use acloud::mail::{self, Header, Message, Part, Purpose};
use acloud::prelude::*;
use acloud::{ErrorKind, Subject, Timestamp, live, log};

use crate::dates::invited;
use crate::ical::{self, Answer};
use crate::provider::{self, Batch, Key};
use crate::tables::{Mailbox, NewMailbox, Signer};

const CHANGES_AT_ONCE: u32 = 50;
const MOST_ROUNDS: usize = 10;
const MESSAGES_AT_ONCE: usize = 20;
const LARGEST_FILE: u64 = 256 * 1024;

pub fn mailbox_of(person: &str) -> Subject {
    Subject::new("mailbox", person)
}

pub fn arrived(person: &str) -> Result<()> {
    live::changed(mailbox_of(person))
}

fn is_calendar(part: &Part) -> bool {
    let kind = part.media_type.to_ascii_lowercase();
    part.size <= LARGEST_FILE
        && (kind.starts_with("text/calendar")
            || kind == "application/ics"
            || part.name.to_lowercase().ends_with(".ics"))
}

struct Sent {
    text: String,
    by: String,
}

fn sent(message: &Message) -> Result<Option<Sent>> {
    let Some(author) = &message.author else {
        return Ok(None);
    };
    for part in message.parts.iter().filter(|part| is_calendar(part)) {
        let bytes = mail::attachment(&message.header.id, part.index)?.bytes()?;
        let text = String::from_utf8_lossy(&bytes).into_owned();
        if ical::has_method(&text) {
            return Ok(Some(Sent {
                text,
                by: author.address.clone(),
            }));
        }
    }
    Ok(None)
}

fn enter(answer: &Answer) -> Result<()> {
    let held = provider::calendars()?;
    let keys: Vec<Key> = held
        .iter()
        .filter(|found| found.role.can_write())
        .map(|found| Key::new(&found.id, &answer.uid))
        .collect();
    let now = Timestamp::now();
    for object in provider::get(&keys)? {
        if let Some(data) = answer.applied(&object.data, now)? {
            Batch::new().quietly().replace(&object, data).apply()?;
        }
    }
    Ok(())
}

fn is_proven(answer: &Answer, sender: &str, signer: Option<&Signer>) -> bool {
    answer.is_from(sender)
        || signer
            .zip(answer.proof.as_deref())
            .is_some_and(|(signer, proof)| signer.proves((&answer.uid, &answer.guest), proof))
}

fn latest(all: &[Sent], signer: Option<&Signer>) -> Vec<Answer> {
    let mut found = BTreeMap::new();
    for one in all {
        let answers = ical::answers(&one.text).into_iter();
        for answer in answers.filter(|answer| is_proven(answer, &one.by, signer)) {
            let date = answer.date.as_ref().map(|date| date.instant());
            let place = (answer.uid.clone(), date, answer.guest.clone());
            found.insert(place, answer);
        }
    }
    found.into_values().collect()
}

fn messages(threads: &[String], unwanted: &[String]) -> Result<Vec<Message>> {
    let is_wanted = |header: &Header| {
        header.has_attachments
            && !header.draft
            && !header.mailboxes.iter().any(|id| unwanted.contains(id))
    };
    let mut headers = mail::headers(threads)?;
    headers.retain(is_wanted);
    headers.sort_by_key(|header| header.at.unix_micros());
    let ids: Vec<String> = headers.into_iter().map(|header| header.id).collect();
    let mut all = Vec::with_capacity(ids.len());
    for chunk in ids.chunks(MESSAGES_AT_ONCE) {
        all.extend(mail::messages(chunk)?);
    }
    all.sort_by_key(|message| message.header.at.unix_micros());
    Ok(all)
}

fn unwanted() -> Result<Vec<String>> {
    let is_unwanted = |purpose| matches!(purpose, Purpose::Junk | Purpose::Trash | Purpose::Sent);
    Ok(mail::mailboxes()?
        .into_iter()
        .filter(|found| is_unwanted(found.purpose))
        .map(|found| found.id)
        .collect())
}

fn unless_changed(done: Result<()>) -> Result<()> {
    match done {
        Err(error) if error.kind() == ErrorKind::Conflict => Err(error),
        Err(error) => {
            log::warn!("a mail about an event was not entered: {}", error.message());
            Ok(())
        }
        Ok(()) => Ok(()),
    }
}

fn take(threads: &[String], unwanted: &[String]) -> Result<()> {
    let mut all = Vec::new();
    for message in messages(threads, unwanted)? {
        all.extend(sent(&message)?);
    }
    for one in &all {
        unless_changed(invited::follow(&one.text, &one.by))?;
    }
    if all.is_empty() {
        return Ok(());
    }
    latest(&all, Signer::known()?.as_ref())
        .iter()
        .try_for_each(|answer| unless_changed(enter(answer)))
}

fn news(mut token: String) -> Result<String> {
    let unwanted = unwanted()?;
    for _ in 0..MOST_ROUNDS {
        let changes = mail::changes(Some(&token), CHANGES_AT_ONCE)?;
        let threads: BTreeSet<String> = changes
            .threads
            .into_iter()
            .filter(|change| !change.gone)
            .map(|change| change.thread)
            .collect();
        if !threads.is_empty() {
            take(&threads.into_iter().collect::<Vec<_>>(), &unwanted)?;
        }
        token = changes.token;
        if !changes.more {
            break;
        }
    }
    Ok(token)
}

pub fn read() -> Result<()> {
    let person = me()?.id;
    let known = Mailbox::query()
        .filter(Mailbox::PERSON.eq(&person))
        .first()?;
    let Some(known) = known else {
        let Ok(start) = mail::changes(None, 1) else {
            return Ok(());
        };
        let token = start.token;
        return Mailbox::insert(NewMailbox { person, token }).map(drop);
    };
    let token = news(known.token)?;
    acloud::db::statement(r#"UPDATE "mailbox" SET "token" = $2 WHERE "person" = $1"#)
        .bind(person)
        .bind(token)
        .execute()
        .map(drop)
}
