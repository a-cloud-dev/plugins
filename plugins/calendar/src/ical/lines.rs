use std::io::{self, BufRead};

const LONGEST: usize = 1_000;
const WORD: usize = size_of::<u64>();
const LOW: u64 = u64::MAX / 255;
const HIGH: u64 = LOW << 7;
const ENDS: u64 = LOW * b'\n' as u64;

pub struct Lines<R> {
    source: R,
    at: u64,
    held: Vec<u8>,
}

pub struct Line<'a> {
    pub text: &'a [u8],
    pub from: u64,
    pub to: u64,
}

fn end_of_line(bytes: &[u8]) -> Option<usize> {
    let (words, rest) = bytes.as_chunks::<WORD>();
    let hit = words.iter().enumerate().find_map(|(place, word)| {
        let differs = u64::from_le_bytes(*word) ^ ENDS;
        let found = differs.wrapping_sub(LOW) & !differs & HIGH;
        (found != 0).then(|| place * WORD + found.trailing_zeros() as usize / 8 + 1)
    });
    let last = || rest.iter().position(|byte| *byte == b'\n');
    hit.or_else(|| last().map(|at| words.len() * WORD + at + 1))
}

impl<R: BufRead> Lines<R> {
    pub const fn new(source: R) -> Self {
        Self {
            source,
            at: 0,
            held: Vec::new(),
        }
    }

    pub fn next(&mut self) -> io::Result<Option<Line<'_>>> {
        let from = self.at;
        self.held.clear();
        loop {
            let found = self.source.fill_buf()?;
            let end = end_of_line(found);
            let length = end.unwrap_or(found.len());
            let room = LONGEST - self.held.len();
            self.held.extend_from_slice(&found[..length.min(room)]);
            self.source.consume(length);
            self.at += length as u64;
            if end.is_some() || length == 0 {
                break;
            }
        }
        let is_over = self.at == from;
        Ok((!is_over).then(|| Line {
            text: self.held.trim_ascii_end(),
            from,
            to: self.at,
        }))
    }
}

#[cfg(test)]
mod tests {
    use std::io::BufReader;

    use super::*;

    #[test]
    fn the_end_of_a_line_is_found_at_every_place() {
        for before in 0..40 {
            let line = "\u{b}\t\u{8a}".repeat(before) + "\nnext\n";
            let place = line.find('\n').unwrap() + 1;
            assert_eq!(end_of_line(line.as_bytes()), Some(place));
        }
        assert_eq!(end_of_line(b"no end at all"), None);
    }

    #[test]
    fn a_line_has_its_place_and_an_endless_one_is_cut() {
        let text = format!("one\r\n{}\ntwo", "x".repeat(5_000));
        let mut lines = Lines::new(BufReader::with_capacity(64, text.as_bytes()));
        let mut seen = Vec::new();
        while let Some(line) = lines.next().unwrap() {
            seen.push((line.text.len(), line.from, line.to));
        }
        assert_eq!(seen, [(3, 0, 5), (1_000, 5, 5_006), (3, 5_006, 5_009)]);
    }
}
