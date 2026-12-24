use std::collections::BTreeMap;

use acloud::prelude::*;

use crate::addressees;
use crate::category::Sorter;
use crate::doc;
use crate::invitation;
use crate::mailbox::{self, Contact, Folders, Kind, Letter};
use crate::outbox;
use crate::people::Me;
use crate::proof::Proof;

pub struct Fresh<'a> {
    after: i64,
    newest: i64,
    me: &'a Me,
    sent: String,
    spam: String,
    wrote: Vec<Vec<Contact>>,
    heard: BTreeMap<String, String>,
    dates: Vec<(String, u32)>,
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
            dates: Vec::new(),
        })
    }

    pub fn meet(&mut self, sorter: &Sorter<'_>, letters: &[Letter]) {
        for letter in letters {
            let head = &letter.head;
            let id = head.id.parse::<i64>().unwrap_or_default();
            if id <= self.after
                || id > self.newest
                || head.is_in(&self.spam)
                || letter.proof.as_ref().is_some_and(Proof::is_forged)
            {
                continue;
            }
            if self.me.is(&head.address) {
                if head.is_in(&self.sent) && !head.handed {
                    self.wrote.push(receivers(letter));
                }
                continue;
            }
            if let Some(index) = invitation::among(&letter.parts) {
                self.dates.push((head.id.clone(), index));
            }
            if sorter.is_in_books(&head.address) {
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
        for (message, index) in &self.dates {
            invitation::arrived(message, *index)?;
        }
        Ok(())
    }
}

pub fn sent(person: &str) -> Result<()> {
    let sent = outbox::arrived(person)?;
    acloud::db::save()?;
    for letter in &sent {
        if let Some(letter) = mailbox::still(letter)? {
            addressees::wrote(&receivers(&letter))?;
        }
    }
    Ok(())
}
