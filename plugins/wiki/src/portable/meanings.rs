use std::collections::BTreeMap;

use super::tokens::{Token, Tokens};

#[derive(Default)]
pub struct Meanings {
    pub lengths: Vec<(usize, u32, u32)>,
    single: BTreeMap<u32, String>,
    ranges: BTreeMap<u32, (u32, Vec<u16>)>,
}

pub fn code(bytes: &[u8]) -> u32 {
    let last = bytes.iter().rev().take(4).rev();
    last.fold(0, |code, byte| (code << 8) | u32::from(*byte))
}

fn units(bytes: &[u8]) -> Vec<u16> {
    if let [one] = bytes {
        return vec![u16::from(*one)];
    }
    let pairs = bytes.chunks_exact(2);
    pairs
        .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
        .collect()
}

fn said(units: &[u16]) -> String {
    String::from_utf16_lossy(units)
}

impl Meanings {
    pub fn read(bytes: &[u8]) -> Self {
        let mut found = Self::default();
        let mut tokens = Tokens::new(bytes);
        while let Some(token) = tokens.next() {
            let Token::Word(word) = token else {
                continue;
            };
            match word.as_str() {
                "begincodespacerange" => found.read_lengths(&mut tokens),
                "beginbfchar" => found.read_single(&mut tokens),
                "beginbfrange" => found.read_ranges(&mut tokens),
                _ => {}
            }
        }
        found
    }

    fn read_lengths(&mut self, tokens: &mut Tokens) {
        while let (Some(Token::Text(low)), Some(Token::Text(high))) = (tokens.next(), tokens.next())
        {
            if (1..=4).contains(&low.len()) {
                self.lengths.push((low.len(), code(&low), code(&high)));
            }
        }
    }

    fn read_single(&mut self, tokens: &mut Tokens) {
        while let Some(Token::Text(from)) = tokens.next() {
            if let Some(Token::Text(to)) = tokens.next() {
                self.single.insert(code(&from), said(&units(&to)));
            }
        }
    }

    fn read_ranges(&mut self, tokens: &mut Tokens) {
        while let Some(Token::Text(low)) = tokens.next() {
            let Some(Token::Text(high)) = tokens.next() else {
                return;
            };
            let (low, high) = (code(&low), code(&high));
            match tokens.next() {
                Some(Token::Text(to)) => {
                    self.ranges.insert(low, (high, units(&to)));
                }
                Some(Token::Open) => {
                    for at in low.. {
                        let Some(Token::Text(to)) = tokens.next() else {
                            break;
                        };
                        self.single.insert(at, said(&units(&to)));
                    }
                }
                _ => return,
            }
        }
    }

    pub fn of(&self, code: u32) -> Option<String> {
        if let Some(found) = self.single.get(&code) {
            return Some(found.clone());
        }
        let (low, (high, first)) = self.ranges.range(..=code).next_back()?;
        if code > *high {
            return None;
        }
        let mut units = first.clone();
        let last = units.last_mut()?;
        *last = last.wrapping_add(u16::try_from(code - low).ok()?);
        Some(said(&units))
    }

    pub fn length_at(&self, bytes: &[u8]) -> Option<usize> {
        let fits = |&&(length, low, high): &&(usize, u32, u32)| {
            bytes
                .get(..length)
                .is_some_and(|part| (low..=high).contains(&code(part)))
        };
        self.lengths.iter().find(fits).map(|found| found.0)
    }
}
