use acloud::prelude::*;

use super::errands::{Outgoing, dispatch, may_post};
use crate::connected;
use crate::language::{german, refuse};
use crate::letter::{self, Letter, new_id};
use crate::mailbox::Contact;
use crate::store::{self, Placed, Turn};

pub struct Post<'a> {
    pub person: &'a str,
    pub from: &'a str,
    pub to: &'a str,
    pub subject: String,
    pub text: String,
    pub parent: Option<String>,
    pub is_automatic: bool,
    pub is_signed: bool,
}

pub fn write_to(post: &Post<'_>) -> Result<()> {
    if !may_post(post.person, 1)? {
        return Err(refuse(
            "You sent too many messages today.",
            "Du hast heute zu viele Nachrichten gesendet.",
        ));
    }
    write(post)
}

pub(super) fn write(post: &Post<'_>) -> Result<()> {
    if connected::is_connected(post.person) {
        return Err(Error::denied());
    }
    let who = |address: &str| Contact {
        name: String::new(),
        address: address.to_owned(),
    };
    let blob = letter::write(&Letter {
        message_id: new_id(post.from),
        from: who(post.from),
        to: vec![who(post.to)],
        cc: Vec::new(),
        bcc: Vec::new(),
        subject: post.subject.clone(),
        text: post.text.clone(),
        html: None,
        references: post.parent.iter().cloned().collect(),
        parent: post.parent.clone(),
        files: Vec::new(),
        date: Timestamp::now(),
        is_automatic: post.is_automatic,
    })?;
    let owner = store::parse_address(post.to);
    let Some(owner) = owner.as_ref().map(store::owner).transpose()?.flatten() else {
        let outgoing = Outgoing {
            person: post.person,
            parcel: None,
            sender: if post.is_automatic { "" } else { post.from },
            blob: &blob,
            is_german: german(),
            is_signed: post.is_signed,
        };
        return dispatch(&outgoing, &[post.to.to_owned()]);
    };
    let arrived = store::prepare(blob)?;
    let placed = Placed {
        folder: store::of_kind(&owner, store::INBOX)?.id.into(),
        ..Placed::default()
    };
    store::add(&Turn::take(&owner)?, &arrived, &placed)?;
    Ok(())
}
