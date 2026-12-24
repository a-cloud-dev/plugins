use std::io::{self, BufRead};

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

    pub fn advance(&mut self, keep: usize) -> io::Result<bool> {
        self.before = self.ending;
        self.start = self.next;
        self.line.clear();
        self.size = 0;
        let mut last = 0;
        loop {
            let found = self.source.fill_buf()?;
            if found.is_empty() {
                self.ending = 0;
                return Ok(self.size > 0);
            }
            let end = found.iter().position(|byte| *byte == b'\n');
            let content = &found[..end.unwrap_or(found.len())];
            let room = keep.saturating_sub(self.line.len()).min(content.len());
            self.line.extend_from_slice(&content[..room]);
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
