use std::collections::BTreeMap;

use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use super::compare::Bases;
use super::hosts::Host;
use super::pointing::{Pointing, is_pointer};
use super::tree::Tree;
use crate::effort::Effort;
use crate::entries::Holds;
use crate::incoming::{self, Opened, media_type};
use crate::language::refuse;
use crate::paths;

const MOST_ASKED: usize = 27;
const MOST_ALONE: usize = 20;

pub struct News {
    pub zip: Opened,
    pub tree: Tree,
    pub head: String,
    alone: BTreeMap<String, Blob>,
    pointing: Pointing,
    packed: String,
}

fn too_much() -> Error {
    refuse(
        "This is too much at once: about 3 MB of text, 5 MB of small files and 20 large files can be fetched together",
        "Das ist zu viel auf einmal: Zusammen lassen sich etwa 3 MB Text, 5 MB kleine Dateien und 20 große Dateien holen",
    )
}

impl News {
    pub fn fetch(host: &Host, head: &str, bases: &Bases, mut effort: Effort) -> Result<Self> {
        let packed = host.files(head)?;
        let used = packed.id.clone();
        let zip = incoming::open(packed)?;
        let tree = host.tree(head)?;
        let pointing = Pointing::of(&zip.attributes()?);
        let mut wanted: Vec<(usize, String, String)> = Vec::new();
        for (at, path) in zip.paths() {
            let known = bases.get(path).map(|base| base.theirs.as_str());
            let mark = tree.mark(path).filter(|mark| Some(*mark) != known);
            if let Some(mark) = mark.filter(|_| !pointing.has(path)) {
                wanted.push((at, path.to_owned(), mark.to_owned()));
            }
        }
        wanted.sort_by_key(|(at, ..)| (!zip.may_be_text(*at), zip.cost(*at)));
        let mut left = MOST_ALONE.min(MOST_ASKED.saturating_sub(tree.asked));
        let mut alone = BTreeMap::new();
        for (at, path, mark) in wanted {
            if effort.spend(zip.cost(at)) {
                continue;
            }
            if zip.may_be_text(at) || left == 0 {
                return Err(too_much());
            }
            left -= 1;
            let mut blob = host.raw(&path, &mark, head)?;
            media_type(paths::name(&path)).clone_into(&mut blob.media_type);
            alone.insert(path, blob);
        }
        Ok(Self {
            zip,
            tree,
            head: head.to_owned(),
            alone,
            pointing,
            packed: used,
        })
    }

    pub fn is_elsewhere(&self, at: usize, path: &str) -> Result<bool> {
        Ok(self.pointing.has(path) || is_pointer(&self.zip.small(at)?))
    }

    pub fn holds(&self, at: usize, path: &str, room: &mut i64) -> Result<Holds> {
        match self.alone.get(path) {
            Some(blob) => Ok(Holds::File(blob.clone())),
            None => self.zip.holds(at, room),
        }
    }

    pub fn done(&self, is_taken: bool) -> Result<()> {
        if !is_taken {
            for blob in self.alone.values() {
                blobs::release(&blob.id)?;
            }
        }
        blobs::release(&self.packed)
    }
}
