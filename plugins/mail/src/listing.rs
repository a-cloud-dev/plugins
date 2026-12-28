use std::collections::{HashMap, HashSet};

use acloud::prelude::*;

use crate::category;
use crate::doc;
use crate::mailbox::{self, Folders, Head, Kind, Narrow};
use crate::outbox::Outbox;
use crate::people::{self, Me};
use crate::places::Place;
use crate::prefs::Prefs;
use crate::sections;
use crate::tables::{Mute, Snooze};
use crate::twins::twins;

pub const PAGE: u32 = 50;
const MOST_TILES: usize = 3;
const PAGES_AT_ONCE: usize = 8;
const ENOUGH: usize = 25;

#[data]
pub struct Tile {
    pub message: String,
    pub index: u32,
    pub name: String,
}

#[data]
pub struct Parting {
    pub message: String,
    pub link: String,
}

#[data]
pub struct Row {
    pub id: String,
    pub message: String,
    pub hits: Vec<String>,
    pub people: Vec<String>,
    pub face: String,
    pub address: String,
    pub to: bool,
    pub drafts: u32,
    pub subject: String,
    pub preview: String,
    pub section: String,
    pub labels: Vec<String>,
    pub count: u32,
    pub unread: bool,
    pub starred: bool,
    pub files: bool,
    pub tiles: Vec<Tile>,
    pub further: u32,
    pub inbox: bool,
    pub muted: bool,
    pub leave: Option<Parting>,
    pub at: Timestamp,
    pub until: Option<Timestamp>,
    pub submission: String,
    pub trouble: String,
}

#[data]
#[derive(Default)]
pub struct Listing {
    pub rows: Vec<Row>,
    pub next: Option<String>,
    pub cut: bool,
    pub unsure: bool,
}

pub struct Sight<'a> {
    pub me: &'a Me,
    pub folders: &'a Folders,
    pub muted: HashSet<String>,
    pub snoozed: HashMap<String, Timestamp>,
    pub leaving: HashSet<String>,
    pub outbox: Outbox,
    pub prefs: Option<Prefs>,
}

impl<'a> Sight<'a> {
    pub fn load(me: &'a Me, folders: &'a Folders) -> Result<Self> {
        let muted = Mute::query().filter(Mute::PERSON.eq(me.id.clone())).all()?;
        let snoozed = Snooze::query()
            .filter(Snooze::PERSON.eq(me.id.clone()))
            .all()?;
        let outbox = Outbox::load(&me.id)?;
        Ok(Self {
            me,
            folders,
            muted: muted.into_iter().map(|row| row.thread).collect(),
            snoozed: snoozed
                .into_iter()
                .map(|row| (row.thread, row.until))
                .collect(),
            leaving: outbox.drafts(),
            outbox,
            prefs: None,
        })
    }

    pub fn is_away(&self, head: &Head) -> bool {
        let gone = [Kind::Trash, Kind::Spam];
        gone.iter().any(|kind| {
            self.folders
                .of(*kind)
                .is_ok_and(|folder| head.is_in(folder))
        })
    }

    pub fn is_draft(&self, head: &Head) -> bool {
        head.draft && !self.leaving.contains(&head.id)
    }

    fn participants(&self, heads: &[&Head]) -> Vec<String> {
        let mut found: Vec<String> = Vec::new();
        for head in heads.iter().filter(|head| !self.is_draft(head)) {
            let name = match self.me.is(&head.address) {
                true => String::new(),
                false => people::sender(head),
            };
            if !found.contains(&name) {
                found.push(name);
            }
        }
        if found.len() > 1 {
            found = found.iter().map(|name| people::first(name)).collect();
        }
        found
    }

    fn face(&self, heads: &[&Head]) -> Option<String> {
        let mut others = heads.iter().rev().filter(|head| !self.me.is(&head.address));
        others.next().map(|head| people::sender(head))
    }

    fn present<'h>(&self, heads: &[&'h Head]) -> Vec<&'h Head> {
        let here = heads.iter().filter(|head| !self.is_away(head));
        here.copied().collect()
    }

    fn once<'h>(&self, heads: Vec<&'h Head>) -> Vec<&'h Head> {
        let double = twins(self.me, self.folders, heads.iter().copied());
        let is_shown = |head: &&Head| !double.iter().any(|twin| twin.sent == head.id);
        heads.into_iter().filter(is_shown).collect()
    }

    fn leave(&self, heads: &[&Head]) -> Option<Parting> {
        let last = heads.last().filter(|head| !self.is_away(head))?;
        (!last.way_out.is_empty()).then(|| Parting {
            message: last.id.clone(),
            link: match last.way_out.starts_with("mailto:") {
                true => last.way_out.clone(),
                false => String::new(),
            },
        })
    }

    pub fn row(&self, heads: &[&Head], place: &Place) -> Option<Row> {
        let folder = place.folder(self.folders).ok().flatten();
        let within: Vec<&Head> = heads
            .iter()
            .filter(|head| match &folder {
                Some(folder) => head.is_in(folder),
                None => !self.is_away(head),
            })
            .filter(|head| *place != Place::Drafts || self.is_draft(head))
            .copied()
            .collect();
        let last = within
            .iter()
            .rev()
            .find(|head| !self.is_draft(head) || *place == Place::Drafts)
            .or_else(|| within.last())?;
        let kept: Vec<&Head> = match place {
            Place::Trash | Place::Spam => self.once(within.clone()),
            _ => self.once(self.present(heads)),
        };
        let named = kept.iter().find(|head| !head.subject.is_empty());
        let subject = &named.unwrap_or(last).subject;
        let to = matches!(place, Place::Sent | Place::Drafts);
        let inbox = self.folders.of(Kind::Inbox).unwrap_or_default();
        Some(Row {
            id: last.talk.clone(),
            message: last.id.clone(),
            hits: Vec::new(),
            people: match to {
                true => people::receivers(last),
                false => self.participants(&kept),
            },
            face: match to {
                true => people::receivers(last)
                    .into_iter()
                    .next()
                    .unwrap_or_default(),
                false => self.face(&kept).unwrap_or_else(|| people::sender(last)),
            },
            address: last.address.clone(),
            to,
            drafts: kept.iter().filter(|head| self.is_draft(head)).count() as u32,
            subject: subject.clone(),
            preview: doc::lead(&last.preview).to_owned(),
            section: String::new(),
            labels: shown_labels(&kept),
            count: kept.iter().filter(|head| !self.is_draft(head)).count() as u32,
            unread: within.iter().any(|head| !head.read && !head.draft),
            starred: kept.iter().any(|head| head.starred),
            files: kept.iter().any(|head| head.files),
            tiles: tiles(&kept),
            further: further(&kept),
            inbox: kept.iter().any(|head| head.is_in(inbox)),
            muted: self.muted.contains(&last.talk),
            leave: self.leave(&kept).filter(|_| !to),
            at: last.at,
            until: self.snoozed.get(&last.talk).copied(),
            submission: String::new(),
            trouble: String::new(),
        })
    }
}

fn tiles(heads: &[&Head]) -> Vec<Tile> {
    let files = heads.iter().rev().flat_map(|head| {
        head.enclosed.iter().map(|file| Tile {
            message: head.id.clone(),
            index: file.index,
            name: file.name.clone(),
        })
    });
    files.take(MOST_TILES).collect()
}

fn further(heads: &[&Head]) -> u32 {
    let all: usize = heads.iter().map(|head| head.enclosed.len()).sum();
    u32::try_from(all.saturating_sub(MOST_TILES)).unwrap_or(u32::MAX)
}

fn shown_labels(heads: &[&Head]) -> Vec<String> {
    let mut labels: Vec<String> = Vec::new();
    for label in heads.iter().flat_map(|head| &head.labels) {
        if !labels.contains(label) && crate::labels::is_label(label) {
            labels.push(label.clone());
        }
    }
    labels
}

pub fn grouped(heads: &[Head]) -> HashMap<&str, Vec<&Head>> {
    let mut found: HashMap<&str, Vec<&Head>> = HashMap::new();
    for head in heads {
        found.entry(head.talk.as_str()).or_default().push(head);
    }
    for some in found.values_mut() {
        some.sort_by_key(|head| (head.at, head.id.parse::<i64>().unwrap_or(0)));
    }
    found
}

pub fn rows(sight: &Sight<'_>, talks: &[String], place: &Place) -> Result<Vec<Row>> {
    if talks.is_empty() {
        return Ok(Vec::new());
    }
    let heads = mailbox::heads(talks)?;
    let grouped = grouped(&heads);
    let found = talks
        .iter()
        .filter_map(|talk| sight.row(grouped.get(talk.as_str())?, place));
    Ok(found.collect())
}

fn is_apart(heads: &[&Head], apart: &[String]) -> bool {
    let mut found = heads.iter().filter_map(|head| category::of(head));
    found.any(|name| apart.iter().any(|one| one == name))
}

pub fn primary(sight: &Sight<'_>, talks: Vec<String>) -> Result<Vec<String>> {
    let apart = sight.prefs.as_ref().map_or(&[][..], Prefs::tabs);
    if apart.is_empty() || talks.is_empty() {
        return Ok(talks);
    }
    let heads = mailbox::heads(&talks)?;
    let grouped = grouped(&heads);
    let is_here = |talk: &String| {
        let heads = grouped.get(talk.as_str());
        heads.is_none_or(|heads| !is_apart(heads, apart))
    };
    Ok(talks.into_iter().filter(is_here).collect())
}

pub fn sifted(
    sight: &Sight<'_>,
    narrow: &Narrow,
    after: Option<&str>,
    keep: impl Fn(&Row, &[&Head]) -> bool,
) -> Result<Listing> {
    let mut found = Listing {
        rows: Vec::new(),
        next: after.map(str::to_owned),
        cut: false,
        unsure: false,
    };
    for _ in 0..PAGES_AT_ONCE {
        let page = mailbox::talks(narrow, found.next.as_deref(), PAGE)?;
        let heads = mailbox::heads(&page.talks)?;
        let grouped = grouped(&heads);
        for talk in &page.talks {
            let Some(heads) = grouped.get(talk.as_str()) else {
                continue;
            };
            let row = sight.row(heads, &Place::Inbox);
            found.rows.extend(row.filter(|row| keep(row, heads)));
        }
        found.next = page.next;
        if found.next.is_none() || found.rows.len() >= ENOUGH {
            break;
        }
    }
    Ok(found)
}

pub fn load(
    sight: &Sight<'_>,
    place: &Place,
    unread: bool,
    after: Option<&str>,
) -> Result<Listing> {
    match place {
        Place::Snoozed => return crate::snooze::listing(sight),
        Place::Scheduled => return crate::outbox::listing(&sight.me.id),
        _ => {}
    }
    let mut narrow = place.narrow(sight.folders)?;
    narrow.unread = unread;
    if let (Place::Inbox, Some(prefs)) = (place, &sight.prefs) {
        if prefs.layout != "tabs" && !unread {
            return sections::load(sight, &prefs.layout, after);
        }
        if !prefs.tabs().is_empty() {
            return sifted(sight, &narrow, after, |_, heads| {
                !is_apart(heads, prefs.tabs())
            });
        }
    }
    let page = mailbox::talks(&narrow, after, PAGE)?;
    let talks = page.talks;
    Ok(Listing {
        rows: rows(sight, &talks, place)?,
        next: page.next,
        cut: false,
        unsure: false,
    })
}
