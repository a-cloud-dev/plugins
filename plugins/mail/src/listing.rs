use std::collections::{HashMap, HashSet};

use acloud::prelude::*;

use crate::mailbox::{self, Folders, Head, Kind};
use crate::people::{self, Me};
use crate::places::Place;
use crate::tables::{Mute, Snooze};

pub const PAGE: u32 = 50;

#[data]
#[derive(Clone)]
pub struct Row {
    pub id: String,
    pub message: String,
    pub people: Vec<String>,
    pub address: String,
    pub to: bool,
    pub drafts: u32,
    pub subject: String,
    pub preview: String,
    pub labels: Vec<String>,
    pub count: u32,
    pub unread: bool,
    pub starred: bool,
    pub files: bool,
    pub inbox: bool,
    pub muted: bool,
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
}

pub struct Sight<'a> {
    pub me: &'a Me,
    pub folders: &'a Folders,
    pub muted: HashSet<String>,
    pub snoozed: HashMap<String, Timestamp>,
    pub leaving: HashSet<String>,
}

impl<'a> Sight<'a> {
    pub fn load(me: &'a Me, folders: &'a Folders) -> Result<Self> {
        let muted = Mute::query().filter(Mute::PERSON.eq(me.id.clone())).all()?;
        let snoozed = Snooze::query()
            .filter(Snooze::PERSON.eq(me.id.clone()))
            .all()?;
        Ok(Self {
            me,
            folders,
            muted: muted.into_iter().map(|row| row.thread).collect(),
            snoozed: snoozed
                .into_iter()
                .map(|row| (row.thread, row.until))
                .collect(),
            leaving: crate::outbox::waiting_drafts(&me.id)?,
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
                false => people::shown(&head.sender, &head.address),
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
            Place::Trash | Place::Spam => within.clone(),
            _ => heads
                .iter()
                .filter(|head| !self.is_away(head))
                .copied()
                .collect(),
        };
        let to = matches!(place, Place::Sent | Place::Drafts);
        let mut labels: Vec<String> = Vec::new();
        for label in kept.iter().flat_map(|head| &head.labels) {
            if !labels.contains(label) && !label.starts_with(['$', '\\']) {
                labels.push(label.clone());
            }
        }
        let inbox = self.folders.of(Kind::Inbox).unwrap_or_default();
        Some(Row {
            id: last.talk.clone(),
            message: last.id.clone(),
            people: match to {
                true => people::receivers(last),
                false => self.participants(&kept),
            },
            address: last.address.clone(),
            to,
            drafts: kept.iter().filter(|head| self.is_draft(head)).count() as u32,
            subject: last.subject.clone(),
            preview: last.preview.clone(),
            labels,
            count: kept.iter().filter(|head| !self.is_draft(head)).count() as u32,
            unread: within.iter().any(|head| !head.read && !head.draft),
            starred: kept.iter().any(|head| head.starred),
            files: kept.iter().any(|head| head.files),
            inbox: kept.iter().any(|head| head.is_in(inbox)),
            muted: self.muted.contains(&last.talk),
            at: last.at,
            until: self.snoozed.get(&last.talk).copied(),
            submission: String::new(),
            trouble: String::new(),
        })
    }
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
    let page = mailbox::talks(&narrow, after, PAGE)?;
    let talks = page.talks;
    Ok(Listing {
        rows: rows(sight, &talks, place)?,
        next: page.next,
    })
}
