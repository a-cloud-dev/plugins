use acloud::notifications::Notification;
use acloud::prelude::*;

use crate::category;
use crate::mailbox::{self, Folders, Head, Kind};
use crate::people::{self, Me};
use crate::tables::Preference;

pub const CHOICES: [&str; 3] = ["main", "all", "none"];
const MOST: usize = 5;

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

pub fn send(me: &Me, folders: &Folders, row: &Preference, messages: &[String]) -> Result<()> {
    if messages.is_empty() || row.notices == "none" {
        return Ok(());
    }
    let inbox = folders.of(Kind::Inbox)?;
    let mut talks = Vec::new();
    for letter in mailbox::lines(messages)? {
        let is_new = !letter.read && letter.is_in(inbox) && !me.is(&letter.address);
        if !is_new || !is_worth(row, &letter) || talks.contains(&letter.talk) {
            continue;
        }
        tell("arrived", row, &letter)?;
        talks.push(letter.talk);
        if talks.len() == MOST {
            break;
        }
    }
    Ok(())
}

pub fn tell(kind: &str, row: &Preference, head: &Head) -> Result<()> {
    Notification::new(kind, row, format!("/?in=inbox&open={}", head.talk))
        .argument("subject", head.subject.clone())
        .argument("sender", people::shown(&head.sender, &head.address))
        .key(format!("mail-{}", head.talk))
        .send(std::slice::from_ref(&row.person))
        .map(|_| ())
}
