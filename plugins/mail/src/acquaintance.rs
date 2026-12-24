use std::collections::BTreeMap;

use acloud::prelude::*;

use crate::addressees;
use crate::category::Sorter;
use crate::doc;
use crate::mailbox::{self, Contact, Folders, Handed, Kind, Letter};
use crate::people::Me;

pub struct Fresh<'a> {
    after: i64,
    newest: i64,
    me: &'a Me,
    sent: String,
    spam: String,
    wrote: Vec<Vec<Contact>>,
    heard: BTreeMap<String, String>,
}

fn receivers(letter: &Letter) -> Vec<Contact> {
    let all = letter.to.iter().chain(&letter.cc).chain(&letter.bcc);
    all.cloned().collect()
}

impl<'a> Fresh<'a> {
    pub fn since(after: i64, newest: i64, me: &'a Me, folders: &Folders) -> Result<Self> {
        Ok(Self {
            after,
            newest,
            me,
            sent: folders.of(Kind::Sent)?.to_owned(),
            spam: folders.of(Kind::Spam)?.to_owned(),
            wrote: Vec::new(),
            heard: BTreeMap::new(),
        })
    }

    pub fn meet(&mut self, sorter: &Sorter<'_>, letters: &[Letter]) {
        for letter in letters {
            let head = &letter.head;
            let id = head.id.parse::<i64>().unwrap_or_default();
            if id <= self.after || id > self.newest || head.is_in(&self.spam) {
                continue;
            }
            if self.me.is(&head.address) {
                if head.is_in(&self.sent) && !head.handed {
                    self.wrote.push(receivers(letter));
                }
            } else if sorter.is_in_books(&head.address) {
                let own = doc::split(&letter.text).0.to_owned();
                self.heard.insert(head.address.to_lowercase(), own);
            }
        }
    }

    pub fn tell(&self) -> Result<()> {
        for people in &self.wrote {
            addressees::wrote(people)?;
        }
        for (address, text) in &self.heard {
            addressees::heard(address, text)?;
        }
        Ok(())
    }
}

pub fn sent(mails: &[&Handed]) -> Result<()> {
    if mails.is_empty() {
        return Ok(());
    }
    acloud::db::save()?;
    for draft in mails.iter().filter_map(|mail| mail.draft.as_deref()) {
        if let Some(letter) = mailbox::still(draft)? {
            addressees::wrote(&receivers(&letter))?;
        }
    }
    Ok(())
}
