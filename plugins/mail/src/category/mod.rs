mod rules;
mod waiting;

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};

use acloud::peer;
use acloud::prelude::*;

use crate::addressees;
use crate::connected;
use crate::mailbox::{self, Folders, Head, Kind, Letter, Marks, Narrow};
use crate::people::Me;
use crate::subscriptions;
use crate::tables::{NewSender, Sender};

pub use waiting::settle;

pub const ALL: [&str; 4] = ["promotions", "social", "updates", "forums"];
const CONTACTS: &str = "contacts";
const PRIMARY: &str = "primary";
const SIGN: &str = "$cat-";
const WAITING: &str = "$unsorted";
const FOR_STRANGERS: [&str; 2] = ["promotions", "updates"];
const MOST_COUNTED: u32 = 100;

#[data]
pub struct Tab {
    pub name: String,
    pub unread: usize,
}

#[data]
#[derive(Clone)]
pub struct Taught {
    pub address: String,
    pub before: Option<String>,
}

pub fn keyword(name: &str) -> String {
    format!("{SIGN}{name}")
}

pub fn of(head: &Head) -> Option<&str> {
    let mut found = head.labels.iter().filter_map(|one| one.strip_prefix(SIGN));
    found.next()
}

pub fn is_known(name: &str) -> bool {
    name == PRIMARY || ALL.contains(&name)
}

pub fn tabs(folders: &Folders, names: &[String], used: &[String]) -> Result<Vec<Tab>> {
    let inbox = folders.of(Kind::Inbox)?.to_owned();
    let count = |name: &String| {
        if !used.contains(&keyword(name)) {
            return Ok(Tab {
                name: name.clone(),
                unread: 0,
            });
        }
        let narrow = Narrow {
            folder: Some(inbox.clone()),
            label: keyword(name),
            unread: true,
            ..Narrow::default()
        };
        Ok(Tab {
            name: name.clone(),
            unread: mailbox::talks(&narrow, None, MOST_COUNTED)?.talks.len(),
        })
    };
    names.iter().map(count).collect()
}

fn held(person: &str, address: &str) -> Result<Option<Sender>> {
    Sender::query()
        .filter(Sender::PERSON.eq(person.to_owned()))
        .filter(Sender::ADDRESS.eq(address.to_lowercase()))
        .first()
}

pub fn teach(person: &str, address: &str, category: Option<&str>) -> Result<Taught> {
    let row = held(person, address)?;
    let before = row.as_ref().map(|row| row.category.clone());
    if let Some(row) = row {
        Sender::delete(row.id)?;
    }
    if let Some(category) = category {
        Sender::insert(NewSender {
            person: person.to_owned(),
            address: address.to_lowercase(),
            category: category.to_owned(),
        })?;
    }
    Ok(Taught {
        address: address.to_owned(),
        before,
    })
}

pub struct Sorter<'a> {
    me: &'a Me,
    is_waiting: bool,
    taught: HashMap<String, String>,
    written: RefCell<HashMap<String, bool>>,
    books: RefCell<BTreeSet<String>>,
    is_silent: Cell<bool>,
}

impl<'a> Sorter<'a> {
    pub fn load(me: &'a Me) -> Result<Self> {
        let rows = Sender::query()
            .filter(Sender::PERSON.eq(me.id.clone()))
            .all()?;
        Ok(Self {
            me,
            is_waiting: connected::is_new_to(&me.id)?,
            taught: rows
                .into_iter()
                .map(|row| (row.address, row.category))
                .collect(),
            written: RefCell::default(),
            books: RefCell::default(),
            is_silent: Cell::default(),
        })
    }

    pub fn meet<'h>(&self, heads: impl IntoIterator<Item = &'h Head>) -> Result<()> {
        let senders: BTreeSet<String> = heads
            .into_iter()
            .filter(|head| !head.draft && !self.me.is(&head.address))
            .map(|head| head.address.to_lowercase())
            .collect();
        self.ask(&senders.into_iter().collect::<Vec<_>>())
    }

    pub fn ask(&self, senders: &[String]) -> Result<()> {
        match addressees::in_books(senders)? {
            Some(known) => self.books.borrow_mut().extend(known),
            None => self.is_silent.set(peer::is_installed(CONTACTS)?),
        }
        Ok(())
    }

    pub fn is_silent(&self) -> bool {
        self.is_silent.get()
    }

    pub fn spare_known(&self, heads: &[Head]) -> Result<bool> {
        let mut is_changed = false;
        for name in FOR_STRANGERS {
            let known = heads
                .iter()
                .filter(|head| of(head) == Some(name) && self.is_spared(&head.address));
            let known: Vec<String> = known.map(|head| head.id.clone()).collect();
            let marks = Marks {
                remove: vec![keyword(name)],
                ..Marks::default()
            };
            mailbox::mark(&known, &marks)?;
            is_changed |= !known.is_empty();
        }
        Ok(is_changed)
    }

    fn is_spared(&self, address: &str) -> bool {
        self.is_in_books(address) && !self.taught.contains_key(&address.to_lowercase())
    }

    pub fn is_in_books(&self, address: &str) -> bool {
        self.books.borrow().contains(&address.to_lowercase())
    }

    pub fn knows(&self, address: &str) -> Result<bool> {
        self.recall(&[address.to_owned()])?;
        Ok(self.is_in_books(address) || self.written.borrow().get(address) == Some(&true))
    }

    pub fn recall(&self, addresses: &[String]) -> Result<()> {
        let mut held = self.written.borrow_mut();
        let new = addresses.iter().filter(|one| !held.contains_key(*one));
        let new: Vec<String> = new.cloned().collect();
        if new.is_empty() {
            return Ok(());
        }
        let written = mailbox::written_to(&new)?;
        held.extend(new.into_iter().map(|one| {
            let is_written = written.contains(&one);
            (one, is_written)
        }));
        Ok(())
    }

    fn judge(&self, letter: &Letter) -> Result<Option<String>> {
        let address = letter.from.address.to_lowercase();
        if let Some(name) = self.taught.get(&address) {
            return Ok((name != PRIMARY).then(|| keyword(name)));
        }
        let way_out = subscriptions::page_out(letter)?.is_some();
        let Some(found) = rules::guess(letter, way_out) else {
            return Ok(None);
        };
        if !FOR_STRANGERS.contains(&found) {
            return Ok(Some(keyword(found)));
        }
        Ok(match (self.knows(&address)?, self.is_waiting) {
            (true, _) => None,
            (false, true) => Some(WAITING.to_owned()),
            (false, false) => Some(keyword(found)),
        })
    }

    pub fn sort(&self, heads: &[Head], letters: &[Letter]) -> Result<bool> {
        let mut sorted: HashMap<String, Vec<String>> = HashMap::new();
        for letter in letters {
            let head = &letter.head;
            if head.draft || of(head).is_some() || self.me.is(&head.address) {
                continue;
            }
            let mut talk = heads.iter().filter(|one| one.talk == head.talk);
            if talk.any(|one| self.me.is(&one.address) && !one.draft) {
                continue;
            }
            let mut talk = heads.iter().filter(|one| one.talk == head.talk);
            let word = match talk.find_map(of) {
                Some(name) if FOR_STRANGERS.contains(&name) && self.is_spared(&head.address) => {
                    None
                }
                Some(name) => Some(keyword(name)),
                None => self.judge(letter)?,
            };
            if let Some(word) = word {
                sorted.entry(word).or_default().push(head.id.clone());
            }
        }
        for (word, messages) in &sorted {
            let marks = Marks {
                add: vec![word.clone()],
                ..Marks::default()
            };
            mailbox::mark(messages, &marks)?;
        }
        Ok(!sorted.is_empty())
    }
}
