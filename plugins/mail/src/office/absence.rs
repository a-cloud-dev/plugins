use acloud::db::statement;
use acloud::prelude::*;

use super::errands::{Outgoing, dispatch, may_post};
use crate::jobs::{Reply, work};
use crate::letter::{self, Letter, new_id};
use crate::mailbox::Contact;
use crate::mime::Envelope;
use crate::store::tables::Absence;
use crate::store::{self, Placed, Turn};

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

pub fn reply(reply: &Reply) -> Result<()> {
    let absence = store::absence(&reply.person)?;
    if !is_active(&absence) {
        return Ok(());
    }
    let subject = match absence.subject.is_empty() {
        true => format!("Re: {}", reply.subject),
        false => absence.subject,
    };
    let parent = reply.parent.clone();
    write((&reply.person, &reply.to), subject, absence.text, parent)
}

pub fn write_to(person: &str, to: &str, subject: &str, text: &str) -> Result<()> {
    if !may_post(person, 1)? {
        return Err(crate::language::refuse(
            "You sent too many messages today.",
            "Du hast heute zu viele Nachrichten gesendet.",
        ));
    }
    write((person, to), subject.to_owned(), text.to_owned(), None)
}

fn write(
    (person, to): (&str, &str),
    subject: String,
    text: String,
    parent: Option<String>,
) -> Result<()> {
    let Some(from) = store::addresses(person)?.into_iter().next() else {
        return Ok(());
    };
    let who = |address: &str| Contact {
        name: String::new(),
        address: address.to_owned(),
    };
    let blob = letter::write(&Letter {
        message_id: new_id(&from),
        from: who(&from),
        to: vec![who(to)],
        cc: Vec::new(),
        bcc: Vec::new(),
        subject,
        text,
        html: None,
        references: parent.iter().cloned().collect(),
        parent,
        files: Vec::new(),
        date: Timestamp::now(),
        is_automatic: true,
    })?;
    let owner = store::parse_address(to);
    let Some(owner) = owner.as_ref().map(store::owner).transpose()?.flatten() else {
        let outgoing = Outgoing {
            person,
            parcel: None,
            sender: "",
            blob: &blob,
            is_german: false,
        };
        return dispatch(&outgoing, &[to.to_owned()]);
    };
    let arrived = store::prepare(blob)?;
    let placed = Placed {
        folder: store::of_kind(&owner, store::INBOX)?.id.into(),
        ..Placed::default()
    };
    store::add(&Turn::take(&owner)?, &arrived, &placed)?;
    Ok(())
}
