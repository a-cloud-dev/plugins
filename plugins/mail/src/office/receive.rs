use std::collections::BTreeSet;

use acloud::blobs::{self, Blob};
use acloud::prelude::*;
use mail_parser::DateTime;

use super::head;
use crate::smtp::{Handed, Reply};
use crate::store::{self, Arrived, Placed, Turn};

const AT_ONCE: u32 = 256 * 1024;

pub struct Receiving {
    pub host: String,
    pub mail: Handed,
}

fn trace(receiving: &Receiving) -> String {
    let mail = &receiving.mail;
    let how = if mail.secure { "ESMTPS" } else { "ESMTP" };
    let date = DateTime::from_timestamp(Timestamp::now().unix_seconds()).to_rfc822();
    format!(
        "Return-Path: <{}>\r\nReceived: from {} ([{}])\r\n\tby {} with {how};\r\n\t{date}\r\n",
        mail.from, mail.helo, mail.peer, receiving.host
    )
}

fn first(mail: &Handed) -> Result<Vec<u8>> {
    match mail.pieces.first() {
        Some(id) => blobs::get(id)?.bytes(),
        None => Ok(mail.last.clone()),
    }
}

fn whole(receiving: &Receiving) -> Result<Result<Blob, Reply>> {
    let mail = &receiving.mail;
    let start = first(mail)?;
    let head = match head::read(&start) {
        Ok(head) => head,
        Err(reply) => return Ok(Err(reply)),
    };
    let mut upload = blobs::create("message.eml", "message/rfc822")?;
    upload.write(trace(receiving).as_bytes())?;
    upload.write(&head.cleaned())?;
    upload.write(&start[head.size..])?;
    for id in mail.pieces.iter().skip(1) {
        let piece = blobs::get(id)?;
        let mut place = 0;
        while place < piece.size {
            let some = piece.read(place, AT_ONCE)?;
            place += some.len() as u64;
            upload.write(&some)?;
        }
    }
    if !mail.pieces.is_empty() {
        upload.write(&mail.last)?;
    }
    upload.finish().map(Ok)
}

fn deliver(person: &str, arrived: &Arrived) -> Result<()> {
    let envelope = arrived
        .shape
        .envelope
        .as_deref()
        .cloned()
        .unwrap_or_default();
    let turn = Turn::take(person)?;
    let fate = store::fate(person, &envelope)?;
    let folder = match fate.folder {
        Some(folder) => folder,
        None => store::of_kind(person, store::INBOX)?.id.into(),
    };
    let placed = Placed {
        folder,
        seen: fate.seen,
        flagged: fate.flagged,
        ..Placed::default()
    };
    store::add(&turn, arrived, &placed)?;
    Ok(())
}

pub fn receive(receiving: &Receiving) -> Result<Reply> {
    let mut people = BTreeSet::new();
    for address in &receiving.mail.to {
        let mark = store::parse_address(address);
        let owner = mark.as_ref().map(store::owner).transpose()?.flatten();
        people.extend(owner);
    }
    if people.is_empty() {
        return Ok(Reply::new(550, "5.1.1 Mailbox unavailable"));
    }
    let blob = match whole(receiving)? {
        Ok(blob) => blob,
        Err(reply) => return Ok(reply),
    };
    let arrived = store::prepare(blob)?;
    for person in &people {
        deliver(person, &arrived)?;
    }
    for id in &receiving.mail.pieces {
        store::let_go(id)?;
    }
    for person in &people {
        acloud::live::changed(crate::hooks::boxes(person))?;
    }
    Ok(Reply::new(250, "2.0.0 Message accepted"))
}
