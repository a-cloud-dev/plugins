use std::io::{self, BufRead};

const ONES: u64 = u64::from_le_bytes([1; 8]);
const HIGH: u64 = ONES << 7;
const BREAKS: u64 = ONES * b'\n' as u64;

fn marks(eight: &[u8; 8]) -> u64 {
    let found = u64::from_le_bytes(*eight) ^ BREAKS;
    found.wrapping_sub(ONES) & !found & HIGH
}

fn break_in(bytes: &[u8]) -> Option<usize> {
    let (eights, rest) = bytes.as_chunks::<8>();
    for (index, eight) in eights.iter().enumerate() {
        let found = marks(eight);
        if found != 0 {
            return Some(index * 8 + found.trailing_zeros() as usize / 8);
        }
    }
    let last = rest.iter().position(|byte| *byte == b'\n');
    last.map(|place| eights.len() * 8 + place)
}

pub struct Lines<R> {
    source: R,
    pub line: Vec<u8>,
    pub start: u64,
    pub next: u64,
    pub size: u64,
    pub ending: u64,
    pub before: u64,
}

impl<R: BufRead> Lines<R> {
    pub fn new(source: R) -> Self {
        Self {
            source,
            line: Vec::new(),
            start: 0,
            next: 0,
            size: 0,
            ending: 0,
            before: 0,
        }
    }

    pub fn advance(&mut self, keep: usize, dashed: usize) -> io::Result<bool> {
        self.before = self.ending;
        self.start = self.next;
        self.line.clear();
        self.size = 0;
        let mut last = 0;
        let mut keep = keep;
        loop {
            let found = self.source.fill_buf()?;
            if found.is_empty() {
                self.ending = 0;
                return Ok(self.size > 0);
            }
            if self.size == 0 && found[0] == b'-' {
                keep = keep.max(dashed);
            }
            let end = break_in(found);
            let content = &found[..end.unwrap_or(found.len())];
            let room = keep.saturating_sub(self.line.len()).min(content.len());
            if room > 0 {
                self.line.extend_from_slice(&content[..room]);
            }
            last = content.last().copied().unwrap_or(last);
            let taken = content.len();
            let used = taken + usize::from(end.is_some());
            self.source.consume(used);
            self.size += taken as u64;
            self.next += used as u64;
            if end.is_some() {
                self.end_at_break(last);
                return Ok(true);
            }
        }
    }

    fn end_at_break(&mut self, last: u8) {
        self.ending = 1;
        if last == b'\r' {
            if self.line.len() as u64 == self.size {
                self.line.pop();
            }
            self.size -= 1;
            self.ending = 2;
        }
    }
}
