use std::io::Read;

use acloud::blobs;
use acloud::prelude::*;

use super::archive::{Archive, Disk};
use super::unpack::{Outcome, Unpacked, blobs_of};
use crate::attachments;

pub const ONE_LOAD: u64 = 16 * 1024 * 1024;
const PART: usize = 128 * 1024;

#[data]
#[derive(Clone, Default)]
pub struct Heavy {
    pub path: String,
    pub name: String,
    pub kind: String,
    file: Unpacked,
    is_whole: bool,
}

#[data]
#[derive(Clone)]
pub struct Ready {
    pub path: String,
    pub blob: Option<String>,
}

#[data]
#[derive(Clone, Default)]
pub struct Load {
    pub under_way: Option<Heavy>,
    pub ready: Vec<Ready>,
}

impl Heavy {
    pub fn new(path: &str, name: &str, kind: &str) -> Self {
        Self {
            path: path.to_owned(),
            name: name.to_owned(),
            kind: kind.to_owned(),
            ..Self::default()
        }
    }

    fn join(&self) -> Result<String> {
        let mut from = Disk::over(blobs_of(&self.file.parts)?);
        let mut whole = blobs::create(&self.name, &self.kind)?;
        let mut part = vec![0; PART];
        loop {
            let length = from.read(&mut part).map_err(Error::internal)?;
            if length == 0 {
                break;
            }
            whole.write(&part[..length])?;
        }
        let whole = whole.finish()?;
        whole.keep()?;
        Ok(whole.id)
    }
}

impl Load {
    pub fn of(&self, path: &str) -> Option<&Ready> {
        self.ready.iter().find(|one| one.path == path)
    }

    fn settle(&mut self, heavy: Heavy, blob: Option<String>) -> Result<()> {
        let mut parts = heavy.file.parts.iter();
        parts.try_for_each(|part| blobs::release(part))?;
        self.ready.push(Ready {
            path: heavy.path,
            blob,
        });
        Ok(())
    }

    pub fn give_up(&mut self) -> Result<bool> {
        match self.under_way.take() {
            Some(heavy) => self.settle(heavy, None).map(|()| true),
            None => Ok(false),
        }
    }

    pub fn go_on(&mut self, archive: &Archive) -> Result<bool> {
        let Some(mut heavy) = self.under_way.take() else {
            return Ok(false);
        };
        if heavy.is_whole {
            let blob = heavy.join()?;
            self.settle(heavy, Some(blob))?;
            return Ok(true);
        }
        let Some((entry, start)) = archive.find(&heavy.path) else {
            self.settle(heavy, None)?;
            return Ok(true);
        };
        let outcome = heavy.file.go_on(&archive.blob, entry, start)?;
        if matches!(outcome, Outcome::Broken) || heavy.file.size > attachments::MOST_BYTES {
            self.settle(heavy, None)?;
            return Ok(true);
        }
        heavy.is_whole = matches!(outcome, Outcome::Whole);
        self.under_way = Some(heavy);
        Ok(true)
    }

    pub fn clear(&mut self) -> Result<()> {
        let held: Vec<String> = self.ready.drain(..).filter_map(|one| one.blob).collect();
        if held.is_empty() {
            return Ok(());
        }
        attachments::release_if_unused(held)
    }

    pub fn scratch(&mut self) -> Vec<String> {
        let under_way = self.under_way.take().into_iter();
        let mut blobs: Vec<String> = under_way.flat_map(|heavy| heavy.file.parts).collect();
        blobs.extend(self.ready.drain(..).filter_map(|one| one.blob));
        blobs
    }
}
