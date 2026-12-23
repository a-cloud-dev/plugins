use acloud::prelude::*;

use crate::jobs::{Waking, work};
use crate::language::refuse;
use crate::listing::{self, Listing, Sight};
use crate::mailbox::{self, Folders, Kind, Marks};
use crate::people;
use crate::places::Place;
use crate::tables::{NewSnooze, Snooze};

const FARTHEST: i64 = 366 * 86_400;

fn of(person: &str) -> acloud::db::Select<Snooze> {
    Snooze::query().filter(Snooze::PERSON.eq(person.to_owned()))
}

pub fn listing(sight: &Sight<'_>) -> Result<Listing> {
    let rows = of(&sight.me.id).order_by(Snooze::UNTIL).all()?;
    let talks: Vec<String> = rows.into_iter().map(|row| row.thread).collect();
    Ok(Listing {
        rows: listing::rows(sight, &talks, &Place::Snoozed)?,
        next: None,
    })
}

fn key(person: &str, talk: &str) -> String {
    format!("{person}-{talk}")
}

pub fn set(person: &str, folders: &Folders, talks: &[String], until: Timestamp) -> Result<()> {
    let now = Timestamp::now();
    let ahead = until.unix_seconds() - now.unix_seconds();
    if !(1..=FARTHEST).contains(&ahead) {
        return Err(refuse(
            "Choose a time in the next 12 months.",
            "Wähle eine Zeit in den nächsten 12 Monaten.",
        ));
    }
    let heads = mailbox::heads(talks)?;
    let inbox = folders.of(Kind::Inbox)?;
    let mut moving = Vec::new();
    for talk in talks {
        let own: Vec<_> = heads.iter().filter(|head| head.talk == *talk).collect();
        let Some(last) = own.iter().rev().find(|head| !head.draft) else {
            continue;
        };
        let held = of(person).filter(Snooze::THREAD.eq(talk.clone())).first()?;
        let mut messages = held.map_or_else(Vec::new, |row| row.messages.0);
        let inside = own.iter().filter(|head| head.is_in(inbox));
        moving.extend(inside.clone().map(|head| head.id.clone()));
        messages.extend(inside.map(|head| head.id.clone()));
        if messages.is_empty() {
            messages.push(last.id.clone());
        }
        forget(person, talk)?;
        Snooze::insert(NewSnooze {
            person: person.to_owned(),
            thread: talk.clone(),
            messages: Json(messages),
            subject: last.subject.clone(),
            sender: people::shown(&last.sender, &last.address),
            until,
            told: false,
        })?;
        let waking = Waking {
            person: person.to_owned(),
            talk: talk.clone(),
        };
        work::WAKE
            .at(until)
            .key(key(person, talk))
            .enqueue(&waking)?;
    }
    mailbox::move_to(&moving, folders.of(Kind::Archive)?)
}

fn forget(person: &str, talk: &str) -> Result<()> {
    acloud::db::statement("DELETE FROM snooze WHERE person = $1 AND thread = $2")
        .bind(person.to_owned())
        .bind(talk.to_owned())
        .execute()?;
    Ok(())
}

fn bring_back(folders: &Folders, rows: Vec<Snooze>, unread: bool) -> Result<()> {
    if rows.is_empty() {
        return Ok(());
    }
    let messages: Vec<String> = rows.iter().flat_map(|row| row.messages.0.clone()).collect();
    for row in &rows {
        Snooze::delete(row.id)?;
    }
    mailbox::move_to(&messages, folders.of(Kind::Inbox)?)?;
    if !unread {
        return Ok(());
    }
    let last: Vec<String> = rows
        .iter()
        .filter_map(|row| row.messages.0.last().cloned())
        .collect();
    let marks = Marks {
        read: Some(false),
        ..Marks::default()
    };
    mailbox::mark(&last, &marks)
}

pub fn wake(person: &str, folders: &Folders) -> Result<bool> {
    let due = of(person).filter(Snooze::UNTIL.le(Timestamp::now()));
    let due = due.all()?;
    let woken = !due.is_empty();
    bring_back(folders, due, true)?;
    Ok(woken)
}

pub fn answered(person: &str, folders: &Folders, inbox: &Listing) -> Result<bool> {
    let talks = inbox.rows.iter().filter(|row| row.until.is_some());
    let talks: Vec<String> = talks.map(|row| row.id.clone()).collect();
    if !talks.is_empty() {
        end(person, folders, &talks)?;
    }
    Ok(!talks.is_empty())
}

pub fn end(person: &str, folders: &Folders, talks: &[String]) -> Result<()> {
    let rows = of(person).filter(Snooze::THREAD.is_in(talks.to_vec()));
    let rows = rows.all()?;
    for row in &rows {
        work::WAKE.cancel(&key(person, &row.thread))?;
    }
    bring_back(folders, rows, false)
}

pub fn tell(waking: &Waking) -> Result<()> {
    let found = of(&waking.person).filter(Snooze::THREAD.eq(waking.talk.clone()));
    let Some(row) = found.first()? else {
        return Ok(());
    };
    if row.told || row.until > Timestamp::now() {
        return Ok(());
    }
    let owner = crate::prefs::load(&waking.person)?;
    acloud::notifications::Notification::new(
        "snoozed",
        &owner,
        format!("/?in=inbox&open={}", row.thread),
    )
    .argument("subject", row.subject.clone())
    .argument("sender", row.sender.clone())
    .key(format!("snoozed-{}", row.thread))
    .send(std::slice::from_ref(&waking.person))?;
    Snooze { told: true, ..row }.update()?;
    acloud::live::changed(crate::hooks::boxes(&waking.person))
}
