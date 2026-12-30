use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use super::compare::Bases;
use super::hosts::Host;
use super::pointing::{Pointing, is_pointer};
use super::tree::Tree;
use crate::effort::{Effort, Kind, of};
use crate::entries::{self, Holds, MOST_TEXT};
use crate::incoming::{self, Opened, media_type};
use crate::paths;

const MOST_ASKED: usize = 27;
const MOST_ALONE: usize = 20;
const ATTRIBUTES: &str = ".gitattributes";
const SMALL: u64 = 1024;
const MOST_ATTRIBUTES: u64 = 64 * 1024;

pub struct Asked<'a> {
    pub head: &'a str,
    pub bases: &'a Bases,
    pub is_alone: bool,
    pub skip: &'a [String],
}

pub struct News {
    pub tree: Tree,
    pub head: String,
    pub left_out: usize,
    pub too_large: Vec<String>,
    files: Vec<String>,
    zip: Option<Opened>,
    alone: BTreeMap<usize, Blob>,
    used: RefCell<BTreeSet<String>>,
    waiting: BTreeSet<usize>,
    pointing: Pointing,
    packed: Option<String>,
}

fn may_be_text(path: &str, size: u64) -> bool {
    paths::may_be_text(paths::name(path)) && size <= MOST_TEXT as u64
}

struct Fetching<'a> {
    host: &'a Host,
    head: &'a str,
    left: usize,
    effort: Effort,
}

impl Fetching<'_> {
    fn raw(&mut self, path: &str, mark: &str) -> Result<Option<Blob>> {
        self.left -= 1;
        let Some(mut blob) = self.host.raw(path, mark, self.head)? else {
            return Ok(None);
        };
        media_type(paths::name(path)).clone_into(&mut blob.media_type);
        Ok(Some(blob))
    }

    fn attributes(&mut self, tree: &Tree) -> Result<String> {
        let Some(mark) = tree.mark(ATTRIBUTES) else {
            return Ok(String::new());
        };
        let found = self.raw(ATTRIBUTES, mark)?;
        let Some(blob) = found.filter(|blob| blob.size <= MOST_ATTRIBUTES) else {
            return Ok(String::new());
        };
        let text = entries::readable(&blob.bytes()?);
        blobs::release(&blob.id)?;
        Ok(text.unwrap_or_default())
    }
}

impl News {
    pub fn fetch(host: &Host, asked: &Asked, effort: Effort) -> Result<Self> {
        let packed = match asked.is_alone {
            true => None,
            false => host.files(asked.head)?,
        };
        let used = packed.as_ref().map(|blob| blob.id.clone());
        let zip = packed.map(incoming::open).transpose()?;
        let tree = host.tree(asked.head)?;
        let mut fetching = Fetching {
            host,
            head: asked.head,
            left: MOST_ALONE.min(MOST_ASKED.saturating_sub(tree.asked)),
            effort,
        };
        let attributes = match &zip {
            Some(zip) => zip.attributes()?,
            None => fetching.attributes(&tree)?,
        };
        let (files, left_out) = match &zip {
            Some(zip) => {
                let all = zip.paths().map(|(_, path)| path.to_owned());
                (all.collect(), zip.left_out)
            }
            None => tree.plain(),
        };
        let mut news = Self {
            head: asked.head.to_owned(),
            left_out,
            too_large: Vec::new(),
            files,
            zip,
            alone: BTreeMap::new(),
            used: RefCell::default(),
            waiting: BTreeSet::new(),
            pointing: Pointing::of(&attributes),
            packed: used,
            tree,
        };
        for (at, mark) in news.wanted(asked) {
            news.take(&mut fetching, at, &mark)?;
        }
        Ok(news)
    }

    fn wanted(&mut self, asked: &Asked) -> Vec<(usize, String)> {
        let mut wanted = Vec::new();
        for (at, path) in self.files.iter().enumerate() {
            let known = asked.bases.get(path).map(|base| base.theirs.as_str());
            let mark = self.tree.mark(path).filter(|mark| Some(*mark) != known);
            let Some(mark) = mark.filter(|_| !self.pointing.has(path)) else {
                continue;
            };
            if asked.skip.contains(path) {
                self.too_large.push(path.clone());
                self.waiting.insert(at);
            } else {
                wanted.push((at, mark.to_owned()));
            }
        }
        wanted.sort_by_key(|(at, _)| match &self.zip {
            Some(zip) => (!zip.may_be_text(*at), zip.cost(*at)),
            None => (!paths::may_be_text(paths::name(&self.files[*at])), 0),
        });
        wanted
    }

    fn take(&mut self, fetching: &mut Fetching, at: usize, mark: &str) -> Result<()> {
        if let Some(zip) = &self.zip {
            if fetching.effort.spend(zip.cost(at)) {
                return Ok(());
            }
            if zip.may_be_text(at) {
                self.waiting.insert(at);
                return Ok(());
            }
        }
        if fetching.left == 0 {
            self.waiting.insert(at);
            return Ok(());
        }
        let path = &self.files[at];
        let Some(blob) = fetching.raw(path, mark)? else {
            self.too_large.push(path.clone());
            self.waiting.insert(at);
            return Ok(());
        };
        let is_text = may_be_text(path, blob.size);
        if is_text && !fetching.effort.spend(of(blob.size, &Kind::Text)) {
            fetching.left = 0;
            self.waiting.insert(at);
            return blobs::release(&blob.id);
        }
        self.alone.insert(at, blob);
        Ok(())
    }

    pub fn paths(&self) -> impl Iterator<Item = (usize, &str)> {
        self.files.iter().map(String::as_str).enumerate()
    }

    pub fn waits(&self, at: usize) -> bool {
        self.waiting.contains(&at)
    }

    pub fn waiting(&self) -> usize {
        self.waiting.len() - self.too_large.len()
    }

    pub fn is_alone(&self) -> bool {
        self.zip.is_none()
    }

    pub fn size(&self, at: usize) -> u64 {
        match (self.alone.get(&at), &self.zip) {
            (Some(blob), _) => blob.size,
            (None, Some(zip)) => zip.size(at),
            (None, None) => 0,
        }
    }

    pub fn is_elsewhere(&self, at: usize) -> Result<bool> {
        if self.pointing.has(&self.files[at]) {
            return Ok(true);
        }
        let start = match (self.alone.get(&at), &self.zip) {
            (Some(blob), _) if blob.size <= SMALL => {
                entries::readable(&blob.bytes()?).unwrap_or_default()
            }
            (None, Some(zip)) => zip.small(at)?,
            _ => String::new(),
        };
        Ok(is_pointer(&start))
    }

    pub fn text(&self, at: usize) -> Result<Option<String>> {
        if let Some(blob) = self.alone.get(&at) {
            return match may_be_text(&self.files[at], blob.size) {
                true => Ok(entries::readable(&blob.bytes()?)),
                false => Ok(None),
            };
        }
        let Some(zip) = self.zip.as_ref().filter(|zip| zip.may_be_text(at)) else {
            return Ok(None);
        };
        let mut room = i64::try_from(MOST_TEXT)?;
        match zip.holds(at, &mut room)? {
            Holds::Text(text) => Ok(Some(text)),
            Holds::File(blob) => blobs::release(&blob.id).map(|()| None),
            _ => Ok(None),
        }
    }

    pub fn holds(&self, at: usize, room: &mut i64) -> Result<Holds> {
        match (self.alone.get(&at), &self.zip) {
            (Some(blob), _) => {
                let made = entries::holding(&self.files[at], blob.clone(), room)?;
                if matches!(made, Holds::File(_)) {
                    self.used.borrow_mut().insert(blob.id.clone());
                }
                Ok(made)
            }
            (None, Some(zip)) => zip.holds(at, room),
            (None, None) => Err(Error::not_found()),
        }
    }

    pub fn done(&self) -> Result<()> {
        let used = self.used.borrow();
        let left = self.alone.values().map(|blob| &blob.id);
        for id in left.filter(|id| !used.contains(*id)).chain(&self.packed) {
            blobs::release(id)?;
        }
        Ok(())
    }
}
