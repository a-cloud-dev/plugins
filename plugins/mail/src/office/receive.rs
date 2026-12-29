use std::collections::BTreeSet;

use acloud::blobs::{self, Blob, Upload};
use acloud::prelude::*;
use mail_parser::DateTime;

use super::head::Head;
use super::{absence, copies, head};
use crate::proof::Proof;
use crate::smtp::{Handed, Reply};
use crate::sorting;
use crate::store::{self, Arrived, Marks, Placed, Turn};

const AT_ONCE: u32 = 256 * 1024;

pub struct Receiving {
    pub host: String,
    pub mail: Handed,
}

fn trace(receiving: &Receiving) -> String {
    let mail = &receiving.mail;
    let how = if mail.secure { "ESMTPS" } else { "ESMTP" };
    let date = DateTime::from_timestamp(Timestamp::now().unix_seconds()).to_rfc822();
    let proof = mail.proof.as_ref();
    let proof = proof.map(|proof| proof.line(&receiving.host));
    let proof = proof.unwrap_or_default();
    format!(
        "Return-Path: <{}>\r\n{proof}Received: from {} ([{}])\r\n\tby {} with {how};\r\n\t{date}\r\n",
        mail.from, mail.helo, mail.peer, receiving.host
    )
}

fn first(mail: &Handed) -> Result<Vec<u8>> {
    match mail.pieces.first() {
        Some(id) => blobs::get(id)?.bytes(),
        None => Ok(mail.last.clone()),
    }
}

fn pour(upload: &mut Upload, id: &str) -> Result<()> {
    let piece = blobs::get(id)?;
    let mut place = 0;
    while place < piece.size {
        let some = piece.read(place, AT_ONCE)?;
        place += some.len() as u64;
        upload.write(&some)?;
    }
    Ok(())
}

pub fn joined(pieces: &[String], last: &[u8]) -> Result<Blob> {
    let mut upload = blobs::create("message.eml", "message/rfc822")?;
    for id in pieces {
        pour(&mut upload, id)?;
    }
    upload.write(last)?;
    upload.finish()
}

pub fn append(
    person: &str,
    (folder, at): (i64, Option<i64>),
    marks: Marks,
    (pieces, last): (&[String], &[u8]),
) -> Result<i64> {
    let arrived = store::prepare(joined(pieces, last)?)?;
    let turn = Turn::take(person)?;
    let is_set = |mark: Option<bool>| mark.unwrap_or_default();
    let placed = Placed {
        folder,
        at: at.map(Timestamp::from_unix_seconds),
        seen: is_set(marks.seen),
        answered: is_set(marks.answered),
        flagged: is_set(marks.flagged),
        deleted: is_set(marks.deleted),
        draft: is_set(marks.draft),
        keywords: marks.words.only.unwrap_or_default(),
        ..Placed::default()
    };
    let added = copies::upload(&turn, &arrived, placed)?;
    for id in pieces {
        store::let_go(id)?;
    }
    Ok(added.uid)
}

pub(super) fn whole(
    mail: &Handed,
    new_head: impl FnOnce(&Head<'_>) -> Result<Result<Vec<u8>, Reply>>,
) -> Result<Result<Blob, Reply>> {
    let start = first(mail)?;
    let head = match head::read(&start) {
        Ok(head) => head,
        Err(reply) => return Ok(Err(reply)),
    };
    let written = match new_head(&head)? {
        Ok(written) => written,
        Err(reply) => return Ok(Err(reply)),
    };
    let mut upload = blobs::create("message.eml", "message/rfc822")?;
    upload.write(&written)?;
    upload.write(&start[head.size..])?;
    for id in mail.pieces.iter().skip(1) {
        pour(&mut upload, id)?;
    }
    if !mail.pieces.is_empty() {
        upload.write(&mail.last)?;
    }
    upload.finish().map(Ok)
}

pub fn deliver(turn: &Turn, arrived: &Arrived, sender: &str) -> Result<()> {
    let person = turn.person.as_str();
    let envelope = arrived.shape.envelope.as_deref();
    let envelope = envelope.cloned().unwrap_or_default();
    let fate = store::fate(person, &envelope)?;
    let is_forged = arrived.proof.as_ref().is_some_and(Proof::is_forged);
    let place = if is_forged { store::JUNK } else { store::INBOX };
    let folder = match fate.folder {
        Some(folder) => folder,
        None => store::of_kind(person, place)?.id.into(),
    };
    let placed = Placed {
        folder,
        seen: fate.seen,
        flagged: fate.flagged,
        ..Placed::default()
    };
    if let Some(added) = store::add(turn, arrived, &placed)? {
        sorting::arrived(person, &added)?;
    }
    match is_forged {
        true => Ok(()),
        false => absence::ask(person, sender, &envelope),
    }
}

pub(super) fn owners(addresses: &[String]) -> Result<BTreeSet<String>> {
    let mut people = BTreeSet::new();
    for address in addresses {
        let mark = store::parse_address(address);
        people.extend(mark.as_ref().map(store::owner).transpose()?.flatten());
    }
    Ok(people)
}

pub(super) fn hand_out(
    mail: &Handed,
    (by, people): (Option<&str>, &BTreeSet<String>),
    blob: Blob,
) -> Result<Reply> {
    let mut arrived = store::prepare(blob)?;
    arrived.proof = mail.proof.clone();
    let all: BTreeSet<&str> = people.iter().map(String::as_str).chain(by).collect();
    for person in all {
        let turn = Turn::take(person)?;
        if by == Some(person) {
            copies::keep(&turn, &arrived)?;
        }
        if people.contains(person) {
            deliver(&turn, &arrived, &mail.from)?;
        }
    }
    for id in &mail.pieces {
        store::let_go(id)?;
    }
    Ok(Reply::new(250, "2.0.0 Message accepted"))
}

pub fn receive(receiving: &Receiving) -> Result<Reply> {
    let people = owners(&receiving.mail.to)?;
    if people.is_empty() {
        return Ok(Reply::new(550, "5.1.1 Mailbox unavailable"));
    }
    let traced = |head: &Head<'_>| {
        let mut written = trace(receiving).into_bytes();
        written.extend(head.cleaned());
        Ok(Ok(written))
    };
    let blob = match whole(&receiving.mail, traced)? {
        Ok(blob) => blob,
        Err(reply) => return Ok(reply),
    };
    hand_out(&receiving.mail, (None, &people), blob)
}
