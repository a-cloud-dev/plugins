use acloud::db::statement;
use acloud::prelude::*;

use super::note::{self, Post};
use crate::jobs::{Reply, work};
use crate::mime::Envelope;
use crate::store;
use crate::store::tables::Absence;

const LONGEST_SUBJECT: usize = 80;

const MACHINES: [&str; 5] = [
    "noreply",
    "no-reply",
    "donotreply",
    "mailer-daemon",
    "postmaster",
];

fn is_machine(address: &str) -> bool {
    let local = address.split('@').next().unwrap_or_default();
    address.is_empty() || MACHINES.iter().any(|name| local.contains(name))
}

fn is_active(absence: &Absence) -> bool {
    let now = Timestamp::now();
    absence.enabled
        && absence.start.is_none_or(|start| now >= start)
        && absence.end.is_none_or(|end| now <= end)
}

fn is_first(person: &str, address: &str) -> Result<bool> {
    let claimed = statement(
        "INSERT INTO replied (person, address, at) VALUES ($1, $2, now())
         ON CONFLICT (person, address) DO UPDATE SET at = now()
         WHERE replied.at < now() - interval '7 days' RETURNING id",
    )
    .bind(person.to_owned())
    .bind(address.to_owned())
    .one::<(i64,)>()?;
    Ok(claimed.is_some())
}

pub fn ask(person: &str, sender: &str, envelope: &Envelope) -> Result<()> {
    let sender = sender.to_ascii_lowercase();
    let absence = store::absence(person)?;
    if envelope.is_automatic || is_machine(&sender) || !is_active(&absence) {
        return Ok(());
    }
    if absence.known && !store::has_written(person, &sender)? {
        return Ok(());
    }
    if store::addresses(person)?.contains(&sender) || !is_first(person, &sender)? {
        return Ok(());
    }
    work::REPLY.enqueue(&Reply {
        person: person.to_owned(),
        to: sender,
        subject: envelope.subject.clone(),
        parent: envelope.id.clone(),
    })
}

fn short(subject: &str) -> String {
    match subject.char_indices().nth(LONGEST_SUBJECT) {
        Some((end, _)) => format!("{}…", subject[..end].trim_end()),
        None => subject.to_owned(),
    }
}

pub fn reply(reply: &Reply) -> Result<()> {
    let absence = store::absence(&reply.person)?;
    if !is_active(&absence) {
        return Ok(());
    }
    let subject = match absence.subject.is_empty() {
        true => format!("Re: {}", short(&reply.subject)),
        false => absence.subject,
    };
    let Some(from) = store::addresses(&reply.person)?.into_iter().next() else {
        return Ok(());
    };
    note::write(&Post {
        person: &reply.person,
        from: &from,
        to: &reply.to,
        subject,
        text: absence.text,
        parent: reply.parent.clone(),
        is_automatic: true,
        is_signed: true,
    })
}
