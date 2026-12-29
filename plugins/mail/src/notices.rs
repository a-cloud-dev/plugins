use acloud::notifications::Notification;
use acloud::prelude::*;

use crate::category;
use crate::connected;
use crate::mailbox::{self, Folders, Head, Kind};
use crate::people::{self, Me};
use crate::prefs;
use crate::store;
use crate::tables::Preference;

pub const CHOICES: [&str; 3] = ["main", "all", "none"];

fn is_worth(row: &Preference, head: &Head) -> bool {
    match row.notices.as_str() {
        "all" => true,
        "main" => category::of(head).is_none_or(|name| {
            let is_tab = row.categories.split(',').any(|one| one == name);
            row.layout != "tabs" || !is_tab
        }),
        _ => false,
    }
}

pub fn send(me: &Me, folders: &Folders, message: &str) -> Result<()> {
    let Some(row) = prefs::find(&me.id)? else {
        return Ok(());
    };
    let inbox = folders.of(Kind::Inbox)?;
    let found = mailbox::lines(&[message.to_owned()])?;
    let is_new = |head: &&Head| !head.read && head.is_in(inbox) && !me.is(&head.address);
    match found.iter().find(is_new) {
        Some(head) if is_worth(&row, head) => tell("arrived", &row, head),
        _ => Ok(()),
    }
}

pub fn tell(kind: &str, row: &Preference, head: &Head) -> Result<()> {
    let person = connected::person_of(&row.person)?;
    if person == store::NOBODY {
        return Ok(());
    }
    let page = connected::page(&row.person, "inbox")? + &head.talk;
    Notification::new(kind, row, page)
        .argument("subject", head.subject.clone())
        .argument("sender", people::sender(head))
        .key(format!("mail-{}", head.talk))
        .send(&[person])
        .map(|_| ())
}
