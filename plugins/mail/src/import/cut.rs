use std::io::{BufRead, Read};

use acloud::prelude::*;

const MARK: &[u8] = b"From ";
const A_LINE: u64 = 64 * 1024;
const LONGEST_HEAD: usize = 256 * 1024;

pub struct Cutter<R> {
    source: R,
    place: u64,
    ahead: Option<Vec<u8>>,
    is_box: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Cut {
    pub envelope: String,
    pub head: Vec<u8>,
    pub end: u64,
}

fn is_blank(line: &[u8]) -> bool {
    matches!(line, b"\n" | b"\r\n")
}

fn is_mark(line: &[u8]) -> bool {
    let has_time =
        |part: &[u8]| part[0].is_ascii_digit() && part[1] == b':' && part[2].is_ascii_digit();
    line.starts_with(MARK) && line.windows(3).any(has_time)
}

fn unescaped(line: &[u8]) -> &[u8] {
    let rest = line.iter().position(|byte| *byte != b'>').unwrap_or(0);
    match rest > 0 && line[rest..].starts_with(MARK) {
        true => &line[1..],
        false => line,
    }
}

struct Writer<'w> {
    write: &'w mut dyn FnMut(&[u8]) -> Result<()>,
    head: Vec<u8>,
    in_head: bool,
    last: u8,
}

impl Writer<'_> {
    fn line(&mut self, line: &[u8], is_start: bool) -> Result<()> {
        if is_start && is_blank(line) {
            self.in_head = false;
        }
        let Some((&end, text)) = line.split_last() else {
            return Ok(());
        };
        let before = text.last().copied().unwrap_or(self.last);
        if end == b'\n' && before != b'\r' {
            self.put(text)?;
            self.put(b"\r\n")?;
        } else {
            self.put(line)?;
        }
        self.last = end;
        Ok(())
    }

    fn put(&mut self, bytes: &[u8]) -> Result<()> {
        if self.in_head && self.head.len() + bytes.len() <= LONGEST_HEAD {
            self.head.extend_from_slice(bytes);
        }
        (self.write)(bytes)
    }
}

impl<R: BufRead> Cutter<R> {
    pub fn at(source: R, place: u64) -> Self {
        Self {
            source,
            place,
            ahead: None,
            is_box: place > 0,
        }
    }

    fn line(&mut self) -> Result<Option<Vec<u8>>> {
        if let Some(line) = self.ahead.take() {
            return Ok(Some(line));
        }
        let mut line = Vec::new();
        let read = (&mut self.source).take(A_LINE).read_until(b'\n', &mut line);
        read.map_err(Error::internal)?;
        Ok((!line.is_empty()).then_some(line))
    }

    fn took(&mut self, line: &[u8]) {
        self.place += line.len() as u64;
    }

    fn start(&mut self) -> Result<Option<String>> {
        while let Some(line) = self.line()? {
            if is_blank(&line) {
                self.took(&line);
                continue;
            }
            self.is_box |= is_mark(&line);
            if !self.is_box {
                self.ahead = Some(line);
                return Ok(Some(String::new()));
            }
            self.took(&line);
            return Ok(Some(String::from_utf8_lossy(&line).trim_end().to_owned()));
        }
        Ok(None)
    }

    pub fn next(&mut self, write: &mut dyn FnMut(&[u8]) -> Result<()>) -> Result<Option<Cut>> {
        let Some(envelope) = self.start()? else {
            return Ok(None);
        };
        let mut writer = Writer {
            write,
            head: Vec::new(),
            in_head: true,
            last: b'\n',
        };
        let mut held: Option<Vec<u8>> = None;
        while let Some(line) = self.line()? {
            let is_start = writer.last == b'\n';
            let after_blank = held.is_some() || writer.head.is_empty();
            if self.is_box && is_start && after_blank && is_mark(&line) {
                self.ahead = Some(line);
                break;
            }
            self.took(&line);
            if let Some(blank) = held.take() {
                writer.line(&blank, true)?;
            }
            if self.is_box && is_start && is_blank(&line) {
                held = Some(line);
                continue;
            }
            let text = match self.is_box && is_start {
                true => unescaped(&line),
                false => &line,
            };
            writer.line(text, is_start)?;
        }
        Ok(Some(Cut {
            envelope,
            head: writer.head,
            end: self.place,
        }))
    }
}
