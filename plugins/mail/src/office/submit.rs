use acloud::prelude::*;
use mail_parser::DateTime;

use super::errands::{Outgoing, dispatch, may_post};
use super::head::Head;
use super::receive::{hand_out, owners, whole};
use crate::language::german;
use crate::letter::new_id;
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
    let from = head.only_address("from");
    let sender = match head.count("sender") {
        0 => from.clone(),
        _ => head.only_address("sender"),
    };
    let (Some(from), Some(sender)) = (from, sender) else {
        return Ok(Err(Reply::new(
            553,
            "5.6.0 The form of the From or Sender line is not clear, write it as \"Name\" <address>",
        )));
    };
    if !may_send_as(person, &from)? || !may_send_as(person, &sender)? {
        return Ok(Err(Reply::new(
            553,
            "5.7.1 From header not owned by the sender",
        )));
    }
    let cleaned = head.sent();
    let mut written = Vec::new();
    if head.count("date") == 0 {
        let date = DateTime::from_timestamp(Timestamp::now().unix_seconds()).to_rfc822();
        written.extend(format!("Date: {date}\r\n").into_bytes());
    }
    if head.count("message-id") == 0 {
        let id = new_id(&from);
        written.extend(format!("Message-ID: <{id}>\r\n").into_bytes());
    }
    written.extend(cleaned);
    Ok(Ok(written))
}

fn beyond_us(addresses: &[String]) -> Result<Vec<String>> {
    let mut outside = Vec::new();
    for address in addresses {
        if reach(address)? == Reach::Elsewhere {
            outside.push(address.clone());
        }
    }
    Ok(outside)
}

pub fn submit(person: &str, mail: &Handed) -> Result<Reply> {
    let people = owners(&mail.to)?;
    let outside = beyond_us(&mail.to)?;
    if !outside.is_empty() && !may_post(person, outside.len())? {
        return Ok(Reply::new(550, "5.7.1 Too many messages today"));
    }
    if people.is_empty() && outside.is_empty() {
        return Ok(Reply::new(550, "5.1.1 Mailbox unavailable"));
    }
    match whole(mail, |head| completed(person, head))? {
        Ok(blob) => {
            let outgoing = Outgoing {
                person,
                parcel: None,
                sender: &mail.from,
                blob: &blob,
                is_german: german(),
                is_signed: true,
            };
            dispatch(&outgoing, &outside)?;
            hand_out(mail, (Some(person), &people), blob)
        }
        Err(reply) => Ok(reply),
    }
}
