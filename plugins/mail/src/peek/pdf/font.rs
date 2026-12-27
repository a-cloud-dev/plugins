use std::collections::HashMap;

use super::super::packed::Room;
use super::objects::Objects;
use super::token::{Token, Tokens, is_named, number, pairs, references, value};

const MOST_CODES: usize = 70_000;
const USUAL_WIDTH: f32 = 500.0;
const NAMES: [(&[u8], &str); 42] = [
    (b"space", " "),
    (b"comma", ","),
    (b"period", "."),
    (b"hyphen", "-"),
    (b"minus", "-"),
    (b"endash", "–"),
    (b"emdash", "—"),
    (b"colon", ":"),
    (b"semicolon", ";"),
    (b"slash", "/"),
    (b"parenleft", "("),
    (b"parenright", ")"),
    (b"quoteright", "’"),
    (b"quoteleft", "‘"),
    (b"quotedblleft", "“"),
    (b"quotedblright", "”"),
    (b"exclam", "!"),
    (b"question", "?"),
    (b"at", "@"),
    (b"percent", "%"),
    (b"ampersand", "&"),
    (b"plus", "+"),
    (b"equal", "="),
    (b"Euro", "€"),
    (b"ff", "ff"),
    (b"fi", "fi"),
    (b"fl", "fl"),
    (b"ffi", "ffi"),
    (b"ffl", "ffl"),
    (b"adieresis", "ä"),
    (b"odieresis", "ö"),
    (b"udieresis", "ü"),
    (b"Adieresis", "Ä"),
    (b"Odieresis", "Ö"),
    (b"Udieresis", "Ü"),
    (b"germandbls", "ß"),
    (b"eacute", "é"),
    (b"egrave", "è"),
    (b"agrave", "à"),
    (b"ccedilla", "ç"),
    (b"bullet", "•"),
    (b"underscore", "_"),
];
const DIGITS: [&[u8]; 10] = [
    b"zero", b"one", b"two", b"three", b"four", b"five", b"six", b"seven", b"eight", b"nine",
];
const WINDOWS: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
];

pub struct Font {
    is_wide: bool,
    is_known: bool,
    letters: HashMap<u32, String>,
    widths: HashMap<u32, f32>,
    width: f32,
}

fn code_of(bytes: &[u8]) -> u32 {
    let last = &bytes[bytes.len().saturating_sub(4)..];
    last.iter().fold(0, |all, byte| all << 8 | u32::from(*byte))
}

fn unicode(bytes: &[u8]) -> String {
    let (pairs, _) = bytes.as_chunks::<2>();
    let units: Vec<u16> = pairs.iter().map(|pair| u16::from_be_bytes(*pair)).collect();
    String::from_utf16_lossy(&units)
}

fn following(text: &str, step: u32) -> String {
    let mut all: Vec<char> = text.chars().collect();
    if let Some(last) = all.last_mut() {
        *last = char::from_u32(u32::from(*last).saturating_add(step)).unwrap_or(' ');
    }
    all.into_iter().collect()
}

fn letters_of(map: &[u8]) -> HashMap<u32, String> {
    let mut all = HashMap::new();
    let mut held: Vec<Vec<u8>> = Vec::new();
    let mut listed: Option<Vec<Vec<u8>>> = None;
    let mut is_range = false;
    for token in Tokens::new(map) {
        match token {
            Token::Word(b"beginbfchar" | b"beginbfrange" | b"begincodespacerange") => {
                is_range = token == Token::Word(b"beginbfrange");
                held.clear();
            }
            Token::Word(b"endcodespacerange") => held.clear(),
            Token::List => listed = Some(Vec::new()),
            Token::ListEnd => {
                let texts = listed.take().unwrap_or_default();
                let start = held.first().map_or(0, |first| code_of(first));
                for (code, text) in (start..).zip(texts) {
                    all.insert(code, unicode(&text));
                }
                held.clear();
            }
            Token::Text(text) => match &mut listed {
                Some(listed) => listed.push(text),
                None => held.push(text),
            },
            _ => {}
        }
        match held.as_slice() {
            [code, text] if !is_range && listed.is_none() => {
                all.insert(code_of(code), unicode(text));
                held.clear();
            }
            [low, high, text] => {
                let (low, high, text) = (code_of(low), code_of(high), unicode(text));
                for code in low..=high {
                    if all.len() >= MOST_CODES {
                        return all;
                    }
                    all.insert(code, following(&text, code - low));
                }
                held.clear();
            }
            _ => {}
        }
    }
    all
}

fn letter(name: &[u8]) -> Option<String> {
    if let [one] = name {
        return Some(char::from(*one).to_string());
    }
    if let Some(digit) = DIGITS.iter().position(|digit| *digit == name) {
        return Some(digit.to_string());
    }
    if let Some((_, text)) = NAMES.iter().find(|(known, _)| *known == name) {
        return Some((*text).to_owned());
    }
    let hex = std::str::from_utf8(name.strip_prefix(b"uni")?).ok()?;
    let code = u32::from_str_radix(hex.get(..4)?, 16).ok()?;
    char::from_u32(code).map(String::from)
}

fn differences(list: &[u8]) -> HashMap<u32, String> {
    let mut code = 0;
    let mut all = HashMap::new();
    for token in Tokens::new(list) {
        match token {
            Token::Number(number) => code = number as u32,
            Token::Name(name) => {
                all.insert(code, letter(name).unwrap_or_default());
                code = code.saturating_add(1);
            }
            _ => {}
        }
    }
    all
}

fn wide_widths(list: &[u8]) -> HashMap<u32, f32> {
    let mut all = HashMap::new();
    let mut held: Vec<f32> = Vec::new();
    let mut listed = None;
    for token in Tokens::new(list).skip(1) {
        match token {
            Token::List => listed = held.pop(),
            Token::ListEnd => {
                listed = None;
                held.clear();
            }
            Token::Number(width) => match &mut listed {
                Some(code) => {
                    all.insert(*code as u32, width);
                    *code += 1.0;
                }
                None => held.push(width),
            },
            _ => {}
        }
        if let [low, high, width] = held.as_slice() {
            for code in *low as u32..=*high as u32 {
                if all.len() >= MOST_CODES {
                    return all;
                }
                all.insert(code, *width);
            }
            held.clear();
        }
    }
    all
}

impl Font {
    fn read(objects: &Objects<'_>, dict: &[u8], room: &mut Room) -> Self {
        let is_wide = is_named(value(dict, b"Subtype"), b"Type0");
        let map = value(dict, b"ToUnicode").map(references);
        let map = map.and_then(|found| objects.stream(*found.first()?, room));
        let mut letters = map.as_deref().map(letters_of).unwrap_or_default();
        if letters.is_empty()
            && let Some(encoding) = objects.inside(dict, b"Encoding")
            && let Some(list) = objects.inside(encoding, b"Differences")
        {
            letters = differences(list);
        }
        let mut font = Self {
            is_wide,
            is_known: !is_wide || !letters.is_empty(),
            letters,
            widths: HashMap::new(),
            width: USUAL_WIDTH,
        };
        if is_wide {
            let below = objects.inside(dict, b"DescendantFonts").map(references);
            let below = below.and_then(|found| objects.dict(*found.first()?));
            if let Some(below) = below {
                font.width = number(value(below, b"DW")).unwrap_or(1000.0);
                let list = objects.inside(below, b"W").unwrap_or_default();
                font.widths = wide_widths(list);
            }
        } else if let Some(list) = objects.inside(dict, b"Widths") {
            let first = number(value(dict, b"FirstChar")).unwrap_or(0.0) as u32;
            let widths = Tokens::new(list).filter_map(|token| match token {
                Token::Number(width) => Some(width),
                _ => None,
            });
            font.widths = (first..).zip(widths).collect();
        }
        font
    }

    pub fn all(objects: &Objects<'_>, resources: &[u8], room: &mut Room) -> HashMap<Vec<u8>, Self> {
        let named = objects.inside(resources, b"Font").unwrap_or_default();
        pairs(named)
            .into_iter()
            .map(|(name, found)| {
                let dict = objects.resolved(found);
                (name.to_vec(), Self::read(objects, dict, room))
            })
            .collect()
    }

    pub fn say(&self, bytes: &[u8], out: &mut String) -> f32 {
        let mut width = 0.0;
        for some in bytes.chunks(if self.is_wide { 2 } else { 1 }) {
            let code = code_of(some);
            width += self.widths.get(&code).unwrap_or(&self.width);
            if let Some(text) = self.letters.get(&code) {
                out.push_str(text);
            } else if !self.is_wide && self.is_known {
                out.push(match code {
                    0x80..=0x9f => WINDOWS[code as usize - 0x80],
                    _ => char::from_u32(code).unwrap_or(' '),
                });
            }
        }
        width / 1000.0
    }
}
