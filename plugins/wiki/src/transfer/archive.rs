use std::io::{self, Read};

use acloud::blobs::{self, Blob, Upload};
use acloud::prelude::*;
use flate2::read::DeflateDecoder;

const WINDOW: u32 = 128 * 1024;
const MOST_ENTRIES: usize = 60_000;
const MOST_DIRECTORY: u64 = 12 * 1024 * 1024;
const TAIL: u64 = 65_557;
const HEAD: usize = 46;
const LOCAL: &[u8] = b"PK\x03\x04";
const ENTRY: &[u8] = b"PK\x01\x02";
const END: &[u8] = b"PK\x05\x06";

pub struct Disk {
    blobs: Vec<Blob>,
    at: u64,
    start: u64,
    held: Vec<u8>,
}

#[derive(Clone)]
pub struct Entry {
    name: String,
    at: u64,
    pub packed: u64,
    pub size: u64,
    pub is_packed: bool,
}

pub struct Archive {
    pub blob: Blob,
    pub taken: u64,
    entries: Vec<Entry>,
}

impl Disk {
    pub fn of(blob: Blob) -> Self {
        Self::over(vec![blob])
    }

    pub fn over(blobs: Vec<Blob>) -> Self {
        Self {
            blobs,
            at: 0,
            start: 0,
            held: Vec::new(),
        }
    }

    fn fetch(&self) -> Result<Vec<u8>> {
        let mut at = self.at;
        for blob in &self.blobs {
            if at < blob.size {
                return blob.read(at, WINDOW);
            }
            at -= blob.size;
        }
        Ok(Vec::new())
    }

    pub fn move_to(&mut self, at: u64) {
        self.at = at;
    }
}

impl Read for Disk {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let end = self.start + self.held.len() as u64;
        if self.at < self.start || self.at >= end {
            let held = self.fetch();
            self.held = held.map_err(|_| io::Error::other("unreadable"))?;
            self.start = self.at;
        }
        let from = usize::try_from(self.at - self.start).map_err(io::Error::other)?;
        let part = self.held.get(from..).unwrap_or_default();
        let length = part.len().min(buffer.len());
        buffer[..length].copy_from_slice(&part[..length]);
        self.at += length as u64;
        Ok(length)
    }
}

fn number(bytes: &[u8], at: usize, length: usize) -> Option<u64> {
    let part = bytes.get(at..at + length)?;
    let each = part.iter().rev();
    Some(each.fold(0, |sum, byte| (sum << 8) | u64::from(*byte)))
}

fn directory(blob: &Blob) -> Result<Option<(u64, u64)>> {
    let length = blob.size.min(TAIL);
    let start = blob.size - length;
    let tail = blob.read(start, u32::try_from(length)?)?;
    let marks = tail.windows(4).rposition(|part| part == END);
    let found = marks.and_then(|at| {
        let size = number(&tail, at + 12, 4)?;
        let offset = number(&tail, at + 16, 4)?;
        (offset + size <= start + at as u64 && size <= MOST_DIRECTORY).then_some((offset, size))
    });
    Ok(found)
}

fn entry(head: &[u8]) -> Option<(Entry, usize)> {
    if !head.starts_with(ENTRY) {
        return None;
    }
    let length = |at: usize| number(head, at, 2).and_then(|found| usize::try_from(found).ok());
    let name = length(28)?;
    let entry = Entry {
        is_packed: match number(head, 10, 2)? {
            0 => false,
            8 => true,
            _ => return None,
        },
        packed: number(head, 20, 4)?,
        size: number(head, 24, 4)?,
        at: number(head, 42, 4)?,
        name: String::from_utf8_lossy(head.get(HEAD..HEAD + name)?).replace('\\', "/"),
    };
    Some((entry, HEAD + name + length(30)? + length(32)?))
}

fn entries(directory: &[u8]) -> Option<Vec<Entry>> {
    let mut found = Vec::new();
    let mut at = 0;
    while at < directory.len() {
        let (one, length) = entry(&directory[at..])?;
        found.push(one);
        at += length;
    }
    (found.len() <= MOST_ENTRIES).then_some(found)
}

pub fn open(blob: &str) -> Result<Option<Archive>> {
    let blob = blobs::get(blob)?;
    let Some((offset, size)) = directory(&blob)? else {
        return Ok(None);
    };
    let mut disk = Disk::of(blob.clone());
    disk.move_to(offset);
    let mut held = Vec::new();
    if disk.take(size).read_to_end(&mut held).is_err() {
        return Ok(None);
    }
    Ok(entries(&held).map(|entries| Archive {
        blob,
        taken: 0,
        entries,
    }))
}

impl Archive {
    pub fn names(&self) -> Vec<&str> {
        let files = self.entries.iter().filter(|one| !one.name.ends_with('/'));
        files.map(|one| one.name.as_str()).collect()
    }

    pub fn has(&self, name: &str) -> bool {
        self.entries.iter().any(|one| one.name == name)
    }

    pub fn size(&self, name: &str) -> u64 {
        let found = self.entries.iter().find(|one| one.name == name);
        found.map_or(0, |one| one.size)
    }

    pub fn find(&self, name: &str) -> Option<(&Entry, u64)> {
        let one = self.entries.iter().find(|one| one.name == name)?;
        let head = self.blob.read(one.at, 30).ok()?;
        if !head.starts_with(LOCAL) {
            return None;
        }
        let start = one.at + 30 + number(&head, 26, 2)? + number(&head, 28, 2)?;
        Some((one, start))
    }

    pub fn stream(&self, name: &str) -> Option<Box<dyn Read>> {
        let (one, start) = self.find(name)?;
        let mut disk = Disk::of(self.blob.clone());
        disk.move_to(start);
        let packed = disk.take(one.packed);
        Some(if one.is_packed {
            Box::new(DeflateDecoder::new(packed))
        } else {
            Box::new(packed)
        })
    }

    pub fn bytes(&self, name: &str, most: u64) -> Option<Vec<u8>> {
        let mut bytes = Vec::new();
        let read = self.stream(name)?.take(most + 1).read_to_end(&mut bytes);
        (read.is_ok() && bytes.len() as u64 <= most).then_some(bytes)
    }

    pub fn text(&self, name: &str, most: u64) -> Option<String> {
        let bytes = self.bytes(name, most)?;
        let text = String::from_utf8_lossy(&bytes);
        Some(text.trim_start_matches('\u{feff}').to_owned())
    }

    pub fn blob(&mut self, path: &str, name: &str, kind: &str, most: u64) -> Result<Option<Blob>> {
        let Some(found) = self.stream(path) else {
            return Ok(None);
        };
        let most = most.min(self.size(path));
        let mut found = found.take(most + 1);
        let mut upload: Upload = blobs::create(name, kind)?;
        let mut part = vec![0; WINDOW as usize];
        let mut size = 0;
        loop {
            let Ok(length) = found.read(&mut part) else {
                return Ok(None);
            };
            if length == 0 {
                break;
            }
            size += length as u64;
            self.taken += length as u64;
            upload.write(&part[..length])?;
        }
        if size > most {
            return Ok(None);
        }
        upload.finish().map(Some)
    }
}
