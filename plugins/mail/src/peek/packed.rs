use std::borrow::Cow;

use miniz_oxide::inflate::{decompress_to_vec_with_limit, decompress_to_vec_zlib_with_limit};

const END: &[u8] = b"PK\x05\x06";
const ENTRY: &[u8] = b"PK\x01\x02";
const LONGEST_END: usize = 66_000;
const ENTRANCE: usize = 1024;
const MOST_ENTRIES: usize = 2_000;

pub struct Room(usize);

impl Room {
    pub const fn new(bytes: usize) -> Self {
        Self(bytes)
    }

    pub const fn left(&self) -> usize {
        self.0
    }

    pub fn take<'b>(&mut self, bytes: &'b [u8]) -> &'b [u8] {
        let some = &bytes[..bytes.len().min(self.0)];
        self.0 -= some.len();
        some
    }

    pub fn enter(&mut self) {
        self.0 = self.0.saturating_sub(ENTRANCE);
    }

    fn inflated(&mut self, bytes: &[u8], is_zlib: bool) -> Vec<u8> {
        if self.0 == 0 {
            return Vec::new();
        }
        let out = match is_zlib {
            true => decompress_to_vec_zlib_with_limit(bytes, self.0),
            false => decompress_to_vec_with_limit(bytes, self.0),
        };
        let out = out.unwrap_or_else(|broken| broken.output);
        self.0 = self.0.saturating_sub(out.len());
        out
    }

    pub fn zlib(&mut self, bytes: &[u8]) -> Vec<u8> {
        self.inflated(bytes, true)
    }
}

fn number(bytes: &[u8], at: usize, count: usize) -> Option<usize> {
    let some = bytes.get(at..at.checked_add(count)?)?;
    Some(
        some.iter()
            .rev()
            .fold(0, |all, byte| all << 8 | usize::from(*byte)),
    )
}

struct Entry<'a> {
    name: &'a [u8],
    is_packed: bool,
    size: usize,
    at: usize,
}

pub struct Archive<'a> {
    bytes: &'a [u8],
    entries: Vec<Entry<'a>>,
}

impl<'a> Archive<'a> {
    pub fn open(bytes: &'a [u8]) -> Option<Self> {
        let tail = bytes.len().saturating_sub(LONGEST_END);
        let end = tail + bytes[tail..].windows(4).rposition(|four| four == END)?;
        let mut at = number(bytes, end + 16, 4)?;
        let mut entries = Vec::new();
        while entries.len() < MOST_ENTRIES && bytes.get(at..)?.starts_with(ENTRY) {
            let name = number(bytes, at + 28, 2)?;
            entries.push(Entry {
                name: bytes.get(at + 46..at + 46 + name)?,
                is_packed: number(bytes, at + 10, 2)? == 8,
                size: number(bytes, at + 20, 4)?,
                at: number(bytes, at + 42, 4)?,
            });
            at += 46 + name + number(bytes, at + 30, 2)? + number(bytes, at + 32, 2)?;
        }
        Some(Self { bytes, entries })
    }

    pub fn numbered(&self, start: &str) -> Vec<String> {
        let mut found: Vec<(u32, String)> = self
            .entries
            .iter()
            .filter_map(|entry| {
                let name = std::str::from_utf8(entry.name).ok()?;
                let number = name.strip_prefix(start)?.strip_suffix(".xml")?;
                Some((number.parse().ok()?, name.to_owned()))
            })
            .collect();
        found.sort_unstable();
        found.into_iter().map(|(_, name)| name).collect()
    }

    pub fn read(&self, name: &str, room: &mut Room) -> Option<Cow<'a, [u8]>> {
        let entry = self
            .entries
            .iter()
            .find(|entry| entry.name == name.as_bytes())?;
        let skipped = number(self.bytes, entry.at + 26, 2)? + number(self.bytes, entry.at + 28, 2)?;
        let start = entry.at + 30 + skipped;
        let body = self.bytes.get(start..start.checked_add(entry.size)?)?;
        Some(match entry.is_packed {
            true => Cow::Owned(room.inflated(body, false)),
            false => Cow::Borrowed(room.take(body)),
        })
    }
}
