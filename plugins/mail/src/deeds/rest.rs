use std::hash::{DefaultHasher, Hash, Hasher};

use acloud::prelude::*;

use super::{Deed, Doer};
use crate::jobs::work;
use crate::mailbox::{self, Folders};
use crate::people::Me;
use crate::undo::Undo;
use crate::wishes;

const UNDO_SECONDS: i64 = 10;
const MOST_KNOWN_BYTES: usize = 32 * 1024;
const PLACING: [&str; 7] = [
    "archive", "trash", "delete", "spam", "inbox", "move", "mute",
];
const MARKING: [&str; 4] = ["read", "unstar", "label", "category"];

#[data]
#[derive(Clone, Default)]
pub struct Judged {
    pub mixed: Vec<String>,
    pub known: Vec<String>,
    pub is_silent: bool,
}

#[data]
#[derive(Clone)]
pub struct Rest {
    person: String,
    key: String,
    deed: Deed,
    than: i64,
    judged: Judged,
}

fn key(person: &str, deed: &Deed) -> String {
    let mut hasher = DefaultHasher::new();
    deed.talks.hash(&mut hasher);
    if !PLACING.contains(&deed.act.as_str()) {
        (&deed.act, &deed.value).hash(&mut hasher);
    }
    format!("{person}/{:x}", hasher.finish())
}

pub fn call_off(person: &str, key: &str) -> Result<bool> {
    let is_own = key
        .strip_prefix(person)
        .is_some_and(|rest| rest.starts_with('/'));
    Ok(is_own && work::FOLLOW.cancel(key)?)
}

impl Doer<'_> {
    pub(super) fn leave_rest(&mut self, deed: &Deed, mut judged: Judged) -> Result<()> {
        let act = deed.act.as_str();
        if !self.is_cut || !(PLACING.contains(&act) || MARKING.contains(&act)) {
            return Ok(());
        }
        let mut room = MOST_KNOWN_BYTES;
        judged.known.retain(|address| {
            let left = room.checked_sub(address.len());
            room = left.unwrap_or(room);
            left.is_some()
        });
        let rest = Rest {
            person: self.me.id.clone(),
            key: key(&self.me.id, deed),
            deed: deed.clone(),
            than: mailbox::newest()? + 1,
            judged,
        };
        let soon = Timestamp::now().unix_seconds() + UNDO_SECONDS;
        let queued = work::FOLLOW.at(Timestamp::from_unix_seconds(soon));
        queued.key(rest.key.clone()).enqueue(&rest)?;
        self.undo.rest = rest.key;
        Ok(())
    }
}

pub fn go_on(rest: Rest) -> Result<()> {
    let person = rest.person.clone();
    mailbox::on_behalf_of(&person, || portion(rest))
}

fn portion(mut rest: Rest) -> Result<()> {
    let ids = mailbox::older(&rest.deed.talks, rest.than)?;
    let Some(last) = ids.last() else {
        return Ok(());
    };
    let (me, folders) = (Me::load()?, Folders::load()?);
    let mut doer = Doer {
        is_rest: true,
        ..Doer::over(&me, &folders, mailbox::lines(&ids)?, &rest.deed)?
    };
    let mut is_left = false;
    let undo = match rest.deed.act.as_str() {
        "delete" => {
            doer.delete()?;
            is_left = doer.is_cut;
            Undo::default()
        }
        "spam" => doer.condemn_rest(&rest.judged)?,
        "mute" => doer.run(&Deed {
            act: "archive".to_owned(),
            ..rest.deed.clone()
        })?,
        _ => doer.run(&rest.deed)?,
    };
    wishes::follow(&rest.person, &undo)?;
    if ids.len() < mailbox::A_PORTION && !is_left {
        return Ok(());
    }
    if !is_left {
        rest.than = last.parse().map_err(|_| Error::not_found())?;
    }
    work::FOLLOW.key(rest.key.clone()).enqueue(&rest)
}
