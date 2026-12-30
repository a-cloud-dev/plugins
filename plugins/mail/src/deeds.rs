use std::collections::{BTreeMap, BTreeSet};

use acloud::prelude::*;

use crate::category;
use crate::index;
use crate::language::refuse;
use crate::mailbox::{self, Folders, Head, Kind, Marks, Narrow};
use crate::outbox::Outbox;
use crate::people::Me;
use crate::places::Place;
use crate::snooze;
use crate::spam;
use crate::tables::{Mute, NewMute};
use crate::twins::twins;
use crate::undo::{self, Marked, Moved, Undo};
use crate::weight;
use crate::wishes;

const MOST: usize = 500;
const A_STEP: u32 = 100;

#[data]
#[derive(Default)]
pub struct Deed {
    pub act: String,
    #[serde(default)]
    pub talks: Vec<String>,
    #[serde(default)]
    pub messages: Vec<String>,
    #[serde(default)]
    pub place: String,
    #[serde(default)]
    pub value: String,
}

pub struct Doer<'a> {
    pub me: &'a Me,
    pub folders: &'a Folders,
    heads: Vec<Head>,
    place: Place,
    undo: Undo,
    by_hand: bool,
}

fn ids<'h>(heads: impl IntoIterator<Item = &'h Head>) -> Vec<String> {
    heads.into_iter().map(|head| head.id.clone()).collect()
}

impl<'a> Doer<'a> {
    pub fn new(me: &'a Me, folders: &'a Folders, deed: &Deed) -> Result<Self> {
        if deed.talks.is_empty() || deed.talks.len() > MOST {
            return Err(refuse(
                "Choose 1 to 500 conversations.",
                "Wähle 1 bis 500 Unterhaltungen.",
            ));
        }
        let mut heads = mailbox::heads(&deed.talks)?;
        if !deed.messages.is_empty() {
            heads.retain(|head| deed.messages.contains(&head.id));
        }
        heads.sort_by_key(|head| (head.at, head.id.parse::<i64>().unwrap_or(0)));
        let place = Place::read(&deed.place);
        if place == Place::Drafts {
            let leaving = Outbox::load(&me.id)?.drafts();
            heads.retain(|head| head.draft && !leaving.contains(&head.id));
        }
        Ok(Self {
            me,
            folders,
            heads,
            place,
            undo: Undo::default(),
            by_hand: false,
        })
    }

    pub fn by_hand(self) -> Self {
        Self {
            by_hand: true,
            ..self
        }
    }

    fn learn(&mut self, spam: bool) -> Result<()> {
        if !self.by_hand {
            return Ok(());
        }
        let heads = match spam {
            true => self.outside(&[Kind::Spam, Kind::Sent, Kind::Drafts])?,
            false => self.within(Kind::Spam)?,
        };
        let heads = heads.into_iter().filter(|head| !self.me.is(&head.address));
        let learned = heads.map(|head| spam::learn(&self.me.id, head, spam));
        self.undo.learned = learned.collect::<Result<_>>()?;
        Ok(())
    }

    fn within(&self, kind: Kind) -> Result<Vec<&Head>> {
        let folder = self.folders.of(kind)?;
        Ok(self
            .heads
            .iter()
            .filter(|head| head.is_in(folder))
            .collect())
    }

    fn outside(&self, kinds: &[Kind]) -> Result<Vec<&Head>> {
        let folders: Vec<&str> = kinds
            .iter()
            .map(|kind| self.folders.of(*kind))
            .collect::<Result<_>>()?;
        let is_out = |head: &&Head| !folders.iter().any(|folder| head.is_in(folder));
        Ok(self.heads.iter().filter(is_out).collect())
    }

    fn moving(&mut self, messages: &[String], to: &str) -> Result<()> {
        for head in self.heads.iter().filter(|head| messages.contains(&head.id)) {
            let Some(from) = head.folders.first() else {
                continue;
            };
            let known = self.undo.moved.iter_mut().find(|one| one.folder == *from);
            match known {
                Some(known) => known.messages.push(head.id.clone()),
                None => self.undo.moved.push(Moved {
                    folder: from.clone(),
                    messages: vec![head.id.clone()],
                }),
            }
        }
        mailbox::move_to(messages, to)
    }

    fn marking(&mut self, messages: Vec<String>, marks: Marks) -> Result<()> {
        if messages.is_empty() {
            return Ok(());
        }
        mailbox::mark(&messages, &marks)?;
        self.undo.marked.push(Marked {
            messages,
            read: marks.read.map(|read| !read),
            starred: marks.starred.map(|starred| !starred),
            add: marks.remove,
            remove: marks.add,
        });
        Ok(())
    }

    fn archive(&mut self) -> Result<()> {
        let from = match &self.place {
            Place::Folder(id) => {
                let here = self.heads.iter().filter(|head| head.is_in(id));
                ids(here)
            }
            _ => ids(self.within(Kind::Inbox)?),
        };
        let archive = self.folders.of(Kind::Archive)?.to_owned();
        self.moving(&from, &archive)
    }

    fn move_to_inbox(&mut self) -> Result<()> {
        let sent = self.folders.of(Kind::Sent)?.to_owned();
        let inbox = self.folders.of(Kind::Inbox)?.to_owned();
        let away = self.outside(&[Kind::Inbox, Kind::Sent, Kind::Drafts])?;
        let (own, others): (Vec<&Head>, Vec<&Head>) =
            away.into_iter().partition(|head| self.me.is(&head.address));
        let (own, others) = (ids(own), ids(others));
        self.moving(&own, &sent)?;
        self.moving(&others, &inbox)
    }

    fn newest(&self, is_better: impl Fn(&Head) -> bool) -> Vec<&Head> {
        let double = twins(self.me, self.folders, &self.heads);
        let is_shown = |head: &&Head| !double.iter().any(|twin| twin.sent == head.id);
        let mut found: BTreeMap<&str, &Head> = BTreeMap::new();
        for head in self.heads.iter().filter(is_shown) {
            let held = found.get(head.talk.as_str());
            if held.is_none_or(|held| is_better(head) || !is_better(held)) {
                found.insert(&head.talk, head);
            }
        }
        found.into_values().collect()
    }

    fn unread(&mut self) -> Result<()> {
        let last = self.newest(|head| !self.me.is(&head.address) && !head.draft);
        let last = ids(last.into_iter().filter(|head| head.read));
        let marks = Marks {
            read: Some(false),
            ..Marks::default()
        };
        self.marking(last, marks)
    }

    fn star(&mut self, on: bool) -> Result<()> {
        let chosen = match on {
            true => {
                let last = self.newest(|head| !head.draft);
                ids(last.into_iter().filter(|head| !head.starred))
            }
            false => ids(self.heads.iter().filter(|head| head.starred)),
        };
        let marks = Marks {
            starred: Some(on),
            ..Marks::default()
        };
        self.marking(chosen, marks)
    }

    fn label(&mut self, changes: &str) -> Result<()> {
        for change in changes.split_whitespace() {
            match (change.strip_prefix('+'), change.strip_prefix('-')) {
                (Some(keyword), _) => self.label_one(keyword, true)?,
                (_, Some(keyword)) => self.label_one(keyword, false)?,
                _ => return Err(Error::invalid("unknown label change")),
            }
        }
        Ok(())
    }

    fn label_one(&mut self, keyword: &str, on: bool) -> Result<()> {
        let has = |head: &&Head| head.labels.iter().any(|one| one == keyword);
        let chosen = ids(self.heads.iter().filter(|head| has(head) != on));
        let mut marks = Marks::default();
        match on {
            true => marks.add.push(keyword.to_owned()),
            false => marks.remove.push(keyword.to_owned()),
        }
        self.marking(chosen, marks)
    }

    fn categorize(&mut self, name: &str) -> Result<()> {
        if !category::is_known(name) {
            return Err(Error::invalid("unknown category"));
        }
        let add = category::ALL
            .contains(&name)
            .then(|| category::keyword(name));
        let foreign = self
            .heads
            .iter()
            .filter(|head| !self.me.is(&head.address) && !head.draft);
        let foreign: Vec<Head> = foreign.cloned().collect();
        let mut groups: BTreeMap<Option<String>, Vec<String>> = BTreeMap::new();
        for head in &foreign {
            let before = category::of(head).map(category::keyword);
            if before != add {
                groups.entry(before).or_default().push(head.id.clone());
            }
        }
        for (before, messages) in groups {
            let marks = Marks {
                add: add.iter().cloned().collect(),
                remove: before.into_iter().collect(),
                ..Marks::default()
            };
            self.marking(messages, marks)?;
        }
        let addresses: BTreeSet<String> = foreign
            .iter()
            .map(|head| head.address.to_lowercase())
            .collect();
        for address in addresses {
            self.undo
                .taught
                .push(category::teach(&self.me.id, &address, Some(name))?);
        }
        Ok(())
    }

    fn move_to_folder(&mut self, folder: &str) -> Result<()> {
        let folder = self.folders.get(folder).ok_or_else(Error::not_found)?;
        let id = folder.id.clone();
        let chosen = match folder.kind {
            Kind::Trash => ids(self.outside(&[Kind::Trash])?),
            _ => ids(self.outside(&[Kind::Sent, Kind::Drafts, Kind::Trash])?),
        };
        let chosen = match chosen.is_empty() {
            true => ids(&self.heads),
            false => chosen,
        };
        self.moving(&chosen, &id)
    }

    fn delete(&mut self) -> Result<()> {
        for kind in [Kind::Trash, Kind::Spam] {
            expel(
                &self.me.id,
                self.folders.of(kind)?,
                &ids(self.within(kind)?),
            )?;
        }
        Ok(())
    }

    fn mute(&mut self, talks: &[String], on: bool) -> Result<()> {
        for talk in talks {
            undo::unmute(&self.me.id, talk)?;
            if on {
                Mute::insert(NewMute {
                    person: self.me.id.clone(),
                    thread: talk.clone(),
                    made_at: Timestamp::now(),
                })?;
            }
        }
        if on {
            self.undo.muted = talks.to_vec();
            self.archive()?;
        }
        Ok(())
    }

    fn snooze(&mut self, talks: &[String], until: &str) -> Result<()> {
        let until: Timestamp = until.parse()?;
        snooze::set(&self.me.id, self.folders, talks, until)?;
        self.undo.snoozed = talks.to_vec();
        Ok(())
    }

    pub fn run(mut self, deed: &Deed) -> Result<Undo> {
        let read = |read| Marks {
            read: Some(read),
            ..Marks::default()
        };
        match deed.act.as_str() {
            "archive" => self.archive()?,
            "trash" => {
                let chosen = ids(self.outside(&[Kind::Trash])?);
                let trash = self.folders.of(Kind::Trash)?.to_owned();
                self.moving(&chosen, &trash)?;
            }
            "delete" => self.delete()?,
            "spam" => {
                self.learn(true)?;
                let chosen = ids(self.outside(&[Kind::Spam, Kind::Sent, Kind::Drafts])?);
                let spam = self.folders.of(Kind::Spam)?.to_owned();
                self.moving(&chosen, &spam)?;
            }
            "inbox" => {
                self.learn(false)?;
                self.move_to_inbox()?;
            }
            "read" => {
                let chosen = ids(self.heads.iter().filter(|head| !head.read));
                self.marking(chosen, read(true))?;
            }
            "unread" => self.unread()?,
            "star" | "unstar" => self.star(deed.act == "star")?,
            "label" => self.label(&deed.value)?,
            "move" => self.move_to_folder(&deed.value)?,
            "category" => self.categorize(&deed.value)?,
            "important" | "unimportant" => {
                let important = deed.act == "important";
                self.undo.weighed = weight::learn(self.me, &self.heads, important)?;
            }
            "mute" | "unmute" => self.mute(&deed.talks, deed.act == "mute")?,
            "snooze" => self.snooze(&deed.talks, &deed.value)?,
            "unsnooze" => snooze::end(&self.me.id, self.folders, &deed.talks)?,
            _ => return Err(Error::invalid("unknown action")),
        }
        Ok(self.undo)
    }
}

fn expel(person: &str, folder: &str, messages: &[String]) -> Result<()> {
    let expelled = mailbox::expel(messages, folder)?;
    let shelf = folder.parse().map_err(|_| Error::not_found())?;
    wishes::deleted(person, &expelled.taken, shelf)?;
    index::forget(&expelled.gone)
}

pub fn empty(person: &str, folders: &Folders, kind: Kind) -> Result<bool> {
    let folder = folders.of(kind)?;
    let narrow = Narrow {
        folder: Some(folder.to_owned()),
        ..Narrow::default()
    };
    for _ in 0..5 {
        let page = mailbox::talks(&narrow, None, A_STEP)?;
        let talks = page.talks;
        if talks.is_empty() {
            return Ok(true);
        }
        let heads = mailbox::heads(&talks)?;
        let messages = ids(heads.iter().filter(|head| head.is_in(folder)));
        expel(person, folder, &messages)?;
    }
    Ok(false)
}
