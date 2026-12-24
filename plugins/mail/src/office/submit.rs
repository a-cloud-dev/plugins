use acloud::prelude::*;
use mail_parser::DateTime;

use super::head::Head;
use super::receive::{hand_out, owners, whole};
use crate::letter::new_id;
use crate::mime::envelope;
use crate::smtp::{Handed, Reach, Reply};
use crate::store;

pub fn may_send_as(person: &str, address: &str) -> Result<bool> {
    let mark = store::parse_address(address);
    let owner = mark.as_ref().map(store::owner).transpose()?.flatten();
    Ok(owner.is_some_and(|owner| owner == person))
}

pub fn reach(address: &str) -> Result<Reach> {
    let Some(mark) = store::parse_address(address) else {
        return Ok(Reach::Unknown);
    };
    if store::owner(&mark)?.is_some() {
        return Ok(Reach::Here);
    }
    Ok(match store::domains()?.contains(&mark.domain) {
        true => Reach::Unknown,
        false => Reach::Elsewhere,
    })
}

fn completed(person: &str, head: &Head<'_>) -> Result<Result<Vec<u8>, Reply>> {
    let cleaned = head.sent();
    let found = envelope(&cleaned);
    let senders = || found.from.iter().chain(&found.sender);
    let mut is_own = head.count("from") == 1 && head.count("sender") <= 1 && !found.from.is_empty();
    for sender in senders() {
        is_own &= may_send_as(person, &sender.address)?;
    }
    if !is_own {
        return Ok(Err(Reply::new(
            553,
            "5.7.1 From header not owned by the sender",
        )));
    }
    let mut written = Vec::new();
    if head.count("date") == 0 {
        let date = DateTime::from_timestamp(Timestamp::now().unix_seconds()).to_rfc822();
        written.extend(format!("Date: {date}\r\n").into_bytes());
    }
    if head.count("message-id") == 0 {
        let id = new_id(&found.from[0].address);
        written.extend(format!("Message-ID: <{id}>\r\n").into_bytes());
    }
    written.extend(cleaned);
    Ok(Ok(written))
}

pub fn submit(person: &str, mail: &Handed) -> Result<Reply> {
    let people = owners(&mail.to)?;
    if people.is_empty() {
        return Ok(Reply::new(550, "5.1.1 Mailbox unavailable"));
    }
    match whole(mail, |head| completed(person, head))? {
        Ok(blob) => hand_out(mail, &people, blob),
        Err(reply) => Ok(reply),
    }
}
