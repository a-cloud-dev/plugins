const STEP: usize = 16;

pub struct Shelf {
    data: Vec<u8>,
    blocks: Vec<usize>,
}

struct Line<'a> {
    shared: usize,
    rest: &'a [u8],
    flags: u8,
    next: usize,
}

impl Shelf {
    pub fn new(data: Vec<u8>) -> Result<Self, String> {
        let mut shelf = Self {
            data,
            blocks: Vec::new(),
        };
        let (mut at, mut number) = (0, 0_usize);
        while at < shelf.data.len() {
            if number.is_multiple_of(STEP) {
                shelf.blocks.push(at);
            }
            at = shelf.line(at).ok_or("the word list is damaged")?.next;
            number += 1;
        }
        Ok(shelf)
    }

    fn line(&self, at: usize) -> Option<Line<'_>> {
        let [shared, length, flags] = *self.data.get(at..at + 3)? else {
            return None;
        };
        let next = at + 3 + usize::from(length);
        Some(Line {
            shared: usize::from(shared),
            rest: self.data.get(at + 3..next)?,
            flags,
            next,
        })
    }

    pub fn find(&self, word: &str) -> Option<u8> {
        let sought = word.as_bytes();
        let after = self
            .blocks
            .partition_point(|&at| self.line(at).is_some_and(|line| line.rest <= sought));
        let mut at = *self.blocks.get(after.checked_sub(1)?)?;
        let mut text = Vec::with_capacity(sought.len() + 16);
        for _ in 0..STEP {
            let line = self.line(at)?;
            text.truncate(line.shared);
            text.extend_from_slice(line.rest);
            match text.as_slice().cmp(sought) {
                std::cmp::Ordering::Equal => return Some(line.flags),
                std::cmp::Ordering::Greater => return None,
                std::cmp::Ordering::Less => at = line.next,
            }
        }
        None
    }

    pub fn each(&self, mut seen: impl FnMut(&str, u8)) {
        let (mut at, mut text) = (0, Vec::new());
        while let Some(line) = self.line(at) {
            text.truncate(line.shared);
            text.extend_from_slice(line.rest);
            if let Ok(word) = std::str::from_utf8(&text) {
                seen(word, line.flags);
            }
            at = line.next;
        }
    }
}
