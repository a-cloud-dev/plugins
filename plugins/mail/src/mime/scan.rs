use std::io::{self, BufRead};

use acloud::prelude::*;

use super::charset::loose;
use super::head::{Described, Envelope, Placed, describe, envelope};
use super::lines::Lines;
use super::{MOST_DEPTH, MOST_HEAD, MOST_PARTS};

const LONGEST_BOUNDARY: usize = 250;
const LONGEST_LINE: u64 = 80;
const MOST_WORDS: usize = 128 * 1024;

#[data]
#[derive(Clone, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Part {
    pub kind: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub params: Vec<(String, String)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub encoding: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub placed: Option<Placed>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub head: u64,
    pub body: u64,
    pub end: u64,
    pub lines: u64,
    #[serde(skip_serializing_if = "super::is_false")]
    pub is_cut: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<Part>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub envelope: Option<Box<Envelope>>,
}

impl Part {
    pub fn param(&self, name: &str) -> Option<&str> {
        let mut all = self.params.iter();
        let found = all.find(|(key, _)| key == name);
        found.map(|(_, value)| value.as_str())
    }

    pub fn is_multipart(&self) -> bool {
        self.kind.starts_with("multipart/")
    }

    pub fn is_placed(&self, how: &str) -> bool {
        self.placed
            .as_ref()
            .is_some_and(|placed| placed.kind == how)
    }

    pub fn is_wrapped(&self) -> bool {
        self.encoding == "base64" && self.size() / (self.lines + 1) <= LONGEST_LINE
    }

    pub fn size(&self) -> u64 {
        self.end.saturating_sub(self.body)
    }

    pub fn unpacked_size(&self) -> u64 {
        let breaks = self.lines.saturating_sub(1) * 2;
        match self.encoding.as_str() {
            "base64" => self.size().saturating_sub(breaks) / 4 * 3,
            _ => self.size(),
        }
    }

    fn described(&mut self, found: Described) {
        self.kind = found.kind.kind;
        self.params = found.kind.params;
        self.id = found.id;
        self.about = found.about;
        self.encoding = found.encoding;
        self.placed = found.placed;
        self.name = found.name;
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Message,
    Child,
    Digested,
}

struct Stop {
    level: usize,
    is_last: bool,
}

struct Scanner<R> {
    lines: Lines<R>,
    boundaries: Vec<Vec<u8>>,
    parts: usize,
    words: usize,
    held: bool,
}

fn field(line: &[u8]) -> Option<(&[u8], &[u8])> {
    if matches!(line.first(), Some(b' ' | b'\t')) {
        return Some((b"", line));
    }
    let end = line.iter().position(|byte| *byte == b':')?;
    let name = line[..end].trim_ascii_end();
    let is_name = !name.is_empty() && name.iter().all(u8::is_ascii_graphic);
    is_name.then_some((name, &line[end..]))
}

fn is_envelope(line: &[u8]) -> bool {
    let mut words = line
        .strip_prefix(b"From ")
        .unwrap_or_default()
        .split(|byte| *byte == b' ');
    let sender = words.find(|word| !word.is_empty()).unwrap_or_default();
    sender == b"MAILER-DAEMON" || sender.contains(&b'@') && words.next().is_some()
}

impl<R: BufRead> Scanner<R> {
    fn next(&mut self, keep: usize) -> io::Result<bool> {
        if std::mem::take(&mut self.held) {
            return Ok(true);
        }
        self.lines.advance(keep, LONGEST_BOUNDARY + 10)
    }

    fn place(&self) -> u64 {
        match self.held {
            true => self.lines.start,
            false => self.lines.next,
        }
    }

    fn describe(&mut self, part: &mut Part, head: &[u8], role: Role) {
        if self.words < MOST_WORDS {
            self.words += head.len();
            part.described(describe(head));
            if role == Role::Message {
                part.envelope = Some(Box::new(envelope(head)));
            }
        } else {
            part.is_cut = true;
        }
        if !part.kind.contains('/') {
            let kind = match role {
                Role::Digested => "message/rfc822",
                _ => "text/plain",
            };
            part.kind = kind.to_owned();
        }
    }

    fn stop(&self) -> Option<Stop> {
        let rest = self.lines.line.strip_prefix(b"--")?;
        let found = self.boundaries.iter().enumerate().rev();
        for (level, boundary) in found {
            let Some(after) = rest.strip_prefix(boundary.as_slice()) else {
                continue;
            };
            let (is_last, after) = match after.strip_prefix(b"--") {
                Some(after) => (true, after),
                None => (false, after),
            };
            if after.iter().all(u8::is_ascii_whitespace) {
                return Some(Stop { level, is_last });
            }
        }
        None
    }

    fn head(&mut self, part: &mut Part) -> io::Result<(Vec<u8>, Option<Stop>)> {
        let mut head = Vec::new();
        part.head = self.place();
        part.body = part.head;
        loop {
            if !self.next(MOST_HEAD)? {
                part.body = self.lines.next;
                return Ok((head, None));
            }
            if let Some(stop) = self.stop() {
                part.body = self.lines.start;
                return Ok((head, Some(stop)));
            }
            if self.lines.size == 0 {
                part.body = self.lines.next;
                return Ok((head, None));
            }
            let is_mbox = is_envelope(&self.lines.line);
            let found = field(&self.lines.line);
            if !is_mbox && found.is_none() {
                part.body = self.lines.start;
                self.held = true;
                return Ok((head, None));
            }
            if is_mbox || part.is_cut {
                continue;
            }
            if head.len() + self.lines.line.len() + 2 > MOST_HEAD {
                part.is_cut = true;
                continue;
            }
            let (name, rest) = found.unwrap_or_default();
            head.extend_from_slice(name);
            head.extend_from_slice(loose(rest).as_bytes());
            head.extend_from_slice(b"\r\n");
        }
    }

    fn skip(&mut self, part: &mut Part) -> io::Result<Option<Stop>> {
        loop {
            if !self.next(0)? {
                part.end = self.lines.next;
                return Ok(None);
            }
            if let Some(stop) = self.stop() {
                part.end = self.ended(part);
                return Ok(Some(stop));
            }
            part.lines += 1;
        }
    }

    fn ended(&self, part: &Part) -> u64 {
        let end = self.lines.start.saturating_sub(self.lines.before);
        end.max(part.body)
    }

    fn many(
        &mut self,
        part: &mut Part,
        boundary: Vec<u8>,
        depth: usize,
    ) -> io::Result<Option<Stop>> {
        let level = self.boundaries.len();
        self.boundaries.push(boundary);
        let mut aside = Part::default();
        let mut stop = self.skip(&mut aside)?;
        while let Some(found) = &stop {
            if found.level != level || found.is_last {
                break;
            }
            if self.parts >= MOST_PARTS {
                part.is_cut = true;
                stop = self.skip(&mut aside)?;
                continue;
            }
            let role = match part.kind == "multipart/digest" {
                true => Role::Digested,
                false => Role::Child,
            };
            let (child, next) = self.part(depth + 1, role)?;
            part.parts.push(child);
            stop = next;
        }
        if part.parts.is_empty() && stop.as_ref().is_none_or(|found| found.level < level) {
            part.kind = "text/plain".to_owned();
            part.lines = aside.lines;
        }
        self.boundaries.truncate(level);
        if stop.as_ref().is_some_and(|found| found.level == level) {
            stop = self.skip(&mut aside)?;
        }
        part.end = match stop {
            Some(_) => self.ended(part),
            None => self.lines.next,
        };
        Ok(stop)
    }

    fn boundary(&mut self, part: &Part) -> io::Result<Option<Vec<u8>>> {
        if !part.is_multipart() {
            return Ok(None);
        }
        let given = part.param("boundary").unwrap_or_default().as_bytes();
        if !given.is_empty() {
            return Ok((given.len() <= LONGEST_BOUNDARY).then(|| given.to_vec()));
        }
        while self.next(0)? {
            if self.lines.size > 0 {
                self.held = true;
                break;
            }
        }
        let line = self.lines.line.strip_prefix(b"--").filter(|_| self.held);
        let guessed = line.unwrap_or_default().trim_ascii();
        let is_usable = !guessed.is_empty() && self.stop().is_none();
        Ok(is_usable.then(|| guessed.to_vec()))
    }

    fn part(&mut self, depth: usize, role: Role) -> io::Result<(Part, Option<Stop>)> {
        self.parts += 1;
        let mut part = Part::default();
        let (head, stop) = self.head(&mut part)?;
        self.describe(&mut part, &head, role);
        if stop.is_some() {
            part.end = part.body;
            return Ok((part, stop));
        }
        let is_deep = depth >= MOST_DEPTH || self.parts >= MOST_PARTS;
        let boundary = self.boundary(&part)?;
        if boundary.is_none() && part.is_multipart() {
            part.kind = "text/plain".to_owned();
        }
        let stop = match boundary {
            Some(boundary) if !is_deep => self.many(&mut part, boundary, depth)?,
            _ if part.kind == "message/rfc822" && !is_deep && is_plain(&part.encoding) => {
                self.nested(&mut part, depth)?
            }
            _ => self.skip(&mut part)?,
        };
        Ok((part, stop))
    }

    fn nested(&mut self, part: &mut Part, depth: usize) -> io::Result<Option<Stop>> {
        let (inner, stop) = self.part(depth + 1, Role::Message)?;
        part.end = match stop {
            Some(_) => self.ended(part),
            None => self.lines.next,
        };
        part.parts.push(inner);
        Ok(stop)
    }
}

fn is_plain(encoding: &str) -> bool {
    matches!(encoding, "" | "7bit" | "8bit" | "binary")
}

pub fn scan(source: impl BufRead) -> io::Result<Part> {
    let mut scanner = Scanner {
        lines: Lines::new(source),
        boundaries: Vec::new(),
        parts: 0,
        words: 0,
        held: false,
    };
    scanner.part(0, Role::Message).map(|(part, _)| part)
}
