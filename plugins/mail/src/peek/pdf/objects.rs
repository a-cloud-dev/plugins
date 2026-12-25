use std::borrow::Cow;
use std::collections::HashMap;

use super::super::packed::Room;
use super::token::{Token, Tokens, is_named, number, references, value};

const MOST_OBJECTS: usize = 50_000;

pub struct Object<'a> {
    pub dict: Cow<'a, [u8]>,
    stream: Option<&'a [u8]>,
}

pub struct Objects<'a> {
    all: HashMap<u32, Object<'a>>,
}

fn find(bytes: &[u8], from: usize, wanted: &[u8]) -> Option<usize> {
    let rest = bytes.get(from..)?;
    let first = *wanted.first()?;
    let mut place = 0;
    loop {
        place += rest.get(place..)?.iter().position(|byte| *byte == first)?;
        if rest[place..].starts_with(wanted) {
            return Some(from + place);
        }
        place += 1;
    }
}

fn number_before(bytes: &[u8], end: usize) -> Option<u32> {
    let mut parts = bytes[end.saturating_sub(24)..end]
        .rsplit(u8::is_ascii_whitespace)
        .filter(|part| !part.is_empty());
    let version = std::str::from_utf8(parts.next()?).ok()?;
    version.parse::<u16>().ok()?;
    let digits = parts.next()?;
    let start = digits.iter().rposition(|byte| !byte.is_ascii_digit());
    let digits = &digits[start.map_or(0, |place| place + 1)..];
    std::str::from_utf8(digits).ok()?.parse().ok()
}

fn printable(stream: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(stream.len() / 5 * 4 + 4);
    let mut held = Vec::with_capacity(5);
    let flush = |held: &mut Vec<u8>, out: &mut Vec<u8>| {
        let count = held.len();
        held.resize(5, 84);
        let all = held.iter().fold(0_u32, |all, digit| {
            all.wrapping_mul(85).wrapping_add(u32::from(*digit))
        });
        out.extend(all.to_be_bytes().iter().take(count.saturating_sub(1)));
        held.clear();
    };
    for byte in stream {
        match byte {
            b'!'..=b'u' => held.push(byte - b'!'),
            b'z' => out.extend([0; 4]),
            b'~' => break,
            _ => {}
        }
        if held.len() == 5 {
            flush(&mut held, &mut out);
        }
    }
    if !held.is_empty() {
        flush(&mut held, &mut out);
    }
    out
}

impl<'a> Objects<'a> {
    pub fn read(bytes: &'a [u8], room: &mut Room) -> Self {
        let mut all = HashMap::new();
        let mut at = 0;
        while let Some(place) = find(bytes, at, b"obj") {
            at = place + 3;
            let Some(id) = number_before(bytes, place) else {
                continue;
            };
            let rest = &bytes[at..];
            let mut tokens = Tokens::new(rest);
            let mut depth = 0_u32;
            for token in tokens.by_ref() {
                match token {
                    Token::Open => depth += 1,
                    Token::Close => depth = depth.saturating_sub(1),
                    Token::Word(b"endobj" | b"stream") => break,
                    _ => {}
                }
                if depth == 0 && token == Token::Close {
                    break;
                }
            }
            let dict = &rest[..tokens.at.min(rest.len())];
            let mut stream = None;
            at += tokens.at;
            if tokens.next() == Some(Token::Word(b"stream")) {
                let start = at + find(&bytes[at..], 0, b"stream").unwrap_or(0) + 6;
                let skipped = match bytes.get(start..start + 2) {
                    Some(b"\r\n") => 2,
                    _ => 1,
                };
                let end = find(bytes, start, b"endstream").unwrap_or(bytes.len());
                stream = bytes.get(start + skipped..end);
                at = end;
            }
            if all.len() < MOST_OBJECTS {
                let dict = Cow::Borrowed(dict);
                all.insert(id, Object { dict, stream });
            }
        }
        let mut objects = Self { all };
        objects.unpack(room);
        objects
    }

    fn unpack(&mut self, room: &mut Room) {
        let mut holders: Vec<u32> = self
            .all
            .iter()
            .filter(|(_, one)| is_named(value(&one.dict, b"Type"), b"ObjStm"))
            .map(|(id, _)| *id)
            .collect();
        holders.sort_unstable();
        for holder in holders {
            let Some(object) = self.all.get(&holder) else {
                continue;
            };
            let first = number(value(&object.dict, b"First")).unwrap_or(0.0) as usize;
            let body = self.stream(holder, room).unwrap_or_default();
            let numbers: Vec<usize> = Tokens::new(body.get(..first).unwrap_or_default())
                .filter_map(|token| match token {
                    Token::Number(number) => Some(number as usize),
                    _ => None,
                })
                .collect();
            let (places, _) = numbers.as_chunks::<2>();
            for (index, [id, start]) in places.iter().enumerate() {
                let end = places.get(index + 1).map(|[_, start]| first + start);
                let end = end.unwrap_or(body.len()).min(body.len());
                let (Some(dict), Ok(id)) = (body.get(first + start..end), u32::try_from(*id))
                else {
                    continue;
                };
                if self.all.len() < MOST_OBJECTS {
                    let dict = Cow::Owned(dict.to_vec());
                    self.all.entry(id).or_insert(Object { dict, stream: None });
                }
            }
        }
    }

    pub fn named(&self, kind: &[u8]) -> Option<&[u8]> {
        self.all
            .values()
            .find(|one| is_named(value(&one.dict, b"Type"), kind))
            .map(|one| one.dict.as_ref())
    }

    pub fn dict(&self, id: u32) -> Option<&[u8]> {
        self.all.get(&id).map(|one| one.dict.as_ref())
    }

    pub fn is_stream(&self, id: u32) -> bool {
        self.all.get(&id).is_some_and(|one| one.stream.is_some())
    }

    pub fn resolved<'s>(&'s self, found: &'s [u8]) -> &'s [u8] {
        let mut tokens = Tokens::new(found);
        if !matches!(tokens.next(), Some(Token::Number(_))) {
            return found;
        }
        let first = references(found).first().copied();
        first.and_then(|id| self.dict(id)).unwrap_or(found)
    }

    pub fn inside<'s>(&'s self, dict: &'s [u8], key: &[u8]) -> Option<&'s [u8]> {
        value(dict, key).map(|found| self.resolved(found))
    }

    pub fn stream(&self, id: u32, room: &mut Room) -> Option<Vec<u8>> {
        room.enter();
        let object = self.all.get(&id)?;
        let stream = object.stream?;
        let filter = self.inside(&object.dict, b"Filter");
        let names: Vec<Token<'_>> = Tokens::new(filter.unwrap_or_default())
            .filter(|token| matches!(token, Token::Name(_)))
            .collect();
        let (is_printable, names) = match names.split_first() {
            Some((Token::Name(b"ASCII85Decode" | b"A85"), rest)) => (true, rest),
            _ => (false, names.as_slice()),
        };
        let stream = match is_printable {
            true => Cow::Owned(printable(stream)),
            false => Cow::Borrowed(stream),
        };
        match names {
            [] => Some(room.take(&stream).to_vec()),
            [Token::Name(b"FlateDecode" | b"Fl")] => Some(room.zlib(&stream)),
            _ => None,
        }
    }
}
