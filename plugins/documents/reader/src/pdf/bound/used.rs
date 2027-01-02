use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use hayro_interpret::hayro_syntax::Filter;
use hayro_interpret::hayro_syntax::object::{Dict, Name, Object, ObjectIdentifier, Stream};

use miniz_oxide::inflate::TINFLStatus;
use miniz_oxide::inflate::core::{DecompressorOxide, decompress, inflate_flags};

use super::Trouble;

const DEEPEST: usize = 20;
const MOST_LOOKED: usize = 13 * 1024 * 1024;
const AT_LEAST: usize = 2_000;
const MOST_PACKED: usize = 8 * 1024;
const ROOM: usize = 64 * 1024;
pub const KINDS: [&[u8]; 7] = [
    b"XObject",
    b"Font",
    b"ExtGState",
    b"ColorSpace",
    b"Pattern",
    b"Shading",
    b"Properties",
];
const COLOURS: &[u8] = KINDS[3];
const NEVER_NAMED: [&[u8]; 3] = [b"DefaultRGB", b"DefaultGray", b"DefaultCMYK"];

#[derive(Clone, Default)]
pub struct Used {
    drawn: HashSet<Vec<u8>>,
    named: HashSet<Vec<u8>>,
}

impl Used {
    pub fn names(&self, kind: &[u8]) -> Vec<&[u8]> {
        let names = if kind == KINDS[0] {
            &self.drawn
        } else {
            &self.named
        };
        let mut names: Vec<&[u8]> = names.iter().map(Vec::as_slice).collect();
        if kind == COLOURS {
            names.extend(NEVER_NAMED);
        }
        names.sort_unstable();
        names.dedup();
        names
    }

    fn note(&mut self, content: &[u8]) {
        let mut at = 0;
        while let Some(next) = memchr::memchr(b'/', &content[at..]) {
            let from = at + next + 1;
            let length = content[from..].iter().position(|byte| !is_regular(*byte));
            at = length.map_or(content.len(), |length| from + length);
            let Some(name) = Name::new_escaped(&content[from..at]) else {
                continue;
            };
            let names = if is_drawn(&content[at..]) {
                &mut self.drawn
            } else {
                &mut self.named
            };
            if !names.contains(name.as_ref()) {
                names.insert(name.as_ref().to_vec());
            }
        }
    }

    fn add(&mut self, more: &Self) -> Vec<Vec<u8>> {
        let new: Vec<Vec<u8>> = more.drawn.difference(&self.drawn).cloned().collect();
        self.drawn.extend(new.iter().cloned());
        self.named.extend(more.named.iter().cloned());
        new
    }
}

fn is_regular(byte: u8) -> bool {
    !matches!(
        byte,
        b'\0'
            | b'\t'
            | b'\n'
            | 12
            | b'\r'
            | b' '
            | b'('
            | b')'
            | b'<'
            | b'>'
            | b'['
            | b']'
            | b'{'
            | b'}'
            | b'/'
            | b'%'
    )
}

fn is_drawn(mut after: &[u8]) -> bool {
    loop {
        match after {
            [b'\0' | b'\t' | b'\n' | 12 | b'\r' | b' ', rest @ ..] => after = rest,
            [b'%', rest @ ..] => {
                let end = rest.iter().position(|byte| matches!(byte, b'\n' | b'\r'));
                after = &rest[end.unwrap_or(rest.len())..];
            }
            _ => return after.starts_with(b"Do"),
        }
    }
}

#[derive(Default)]
struct Unpacking {
    state: DecompressorOxide,
    room: Vec<u8>,
}

impl Unpacking {
    fn plain(&mut self, stream: &Stream<'_>) -> Option<usize> {
        let has_more = ["DecodeParms", "DP"]
            .into_iter()
            .any(|name| stream.dict().contains_key(name));
        if has_more || stream.filters().as_slice() != [Filter::FlateDecode] {
            return None;
        }
        let packed = stream.raw_data();
        if packed.len() > MOST_PACKED {
            return None;
        }
        self.state.init();
        self.room.resize(self.room.len().max(ROOM), 0);
        let flags = inflate_flags::TINFL_FLAG_PARSE_ZLIB_HEADER
            | inflate_flags::TINFL_FLAG_IGNORE_ADLER32
            | inflate_flags::TINFL_FLAG_USING_NON_WRAPPING_OUTPUT_BUF;
        let (mut read, mut filled) = (0, 0);
        loop {
            let rest = packed.get(read..)?;
            let (told, more, put) =
                decompress(&mut self.state, rest, &mut self.room, filled, flags);
            read += more;
            filled += put;
            match told {
                TINFLStatus::Done => return Some(filled),
                TINFLStatus::HasMoreOutput if self.room.len() < MOST_LOOKED => {
                    self.room.resize(self.room.len() * 2, 0);
                }
                _ => return None,
            }
        }
    }
}

#[derive(Default)]
pub struct Uses<'a> {
    kinds: HashMap<(ObjectIdentifier, &'static [u8]), Dict<'a>>,
    unpacking: Unpacking,
    forms: HashMap<ObjectIdentifier, (Used, Used)>,
    looked: usize,
}

impl<'a> Uses<'a> {
    pub fn things(&mut self, held: &Dict<'a>, kind: &'static [u8]) -> Dict<'a> {
        let things = || held.get::<Dict<'a>>(kind).unwrap_or_default();
        match held.obj_id() {
            Some(id) => self.kinds.entry((id, kind)).or_insert_with(things).clone(),
            None => things(),
        }
    }

    pub fn page(&mut self, page: &Dict<'a>, held: &Dict<'a>) -> Result<Used, Trouble> {
        let parts: Vec<Stream<'a>> = match page.get::<Object<'a>>("Contents") {
            Some(Object::Stream(stream)) => vec![stream],
            Some(Object::Array(parts)) => parts.iter::<Stream<'a>>().collect(),
            _ => Vec::new(),
        };
        let mut used = Used::default();
        if let [part] = parts.as_slice() {
            self.read(part, &mut used)?;
        } else {
            let mut content = Vec::new();
            for part in &parts {
                content.extend_from_slice(&self.decoded(part)?);
                content.push(b'\n');
            }
            used.note(&content);
        }
        Ok(self.below(used, held, 0)?.0)
    }

    pub fn form(
        &mut self,
        form: &Stream<'a>,
        held: &Dict<'a>,
        depth: usize,
    ) -> Result<(Used, Used), Trouble> {
        if let Some(known) = self.forms.get(&form.obj_id()) {
            return Ok(known.clone());
        }
        if depth > DEEPEST {
            return Err(Trouble::Damaged);
        }
        self.forms.insert(form.obj_id(), Default::default());
        let mut used = Used::default();
        self.read(form, &mut used)?;
        let found = self.below(used, held, depth + 1)?;
        self.forms.insert(form.obj_id(), found.clone());
        Ok(found)
    }

    fn read(&mut self, stream: &Stream<'_>, used: &mut Used) -> Result<(), Trouble> {
        used.note(&self.decoded(stream)?);
        Ok(())
    }

    fn decoded<'s>(&'s mut self, stream: &Stream<'s>) -> Result<Cow<'s, [u8]>, Trouble> {
        let plain = if let Some(filled) = self.unpacking.plain(stream) {
            self.looked += AT_LEAST + filled;
            Cow::Borrowed(&self.unpacking.room[..filled])
        } else {
            let plain = stream.decoded().map_err(|_| Trouble::Damaged)?;
            self.looked += ROOM / 2 + plain.len() / 2;
            plain
        };
        if self.looked > MOST_LOOKED {
            return Err(Trouble::TooLarge);
        }
        Ok(plain)
    }

    fn below(
        &mut self,
        mut used: Used,
        held: &Dict<'a>,
        depth: usize,
    ) -> Result<(Used, Used), Trouble> {
        let mut loose = Used::default();
        let mut seen = HashSet::new();
        let forms = self.things(held, KINDS[0]);
        let fonts = self.things(held, KINDS[1]);
        for name in fonts
            .keys()
            .filter(|name| used.named.contains(name.as_ref()))
            .collect::<Vec<_>>()
        {
            let font = fonts.get::<Dict<'a>>(name.as_ref()).unwrap_or_default();
            let letters = font.get::<Dict<'a>>("CharProcs").unwrap_or_default();
            if letters.is_empty() || font.contains_key("Resources") {
                continue;
            }
            for letter in letters.keys() {
                if let Some(letter) = letters.get::<Stream<'a>>(letter.as_ref()) {
                    self.read(&letter, &mut used)?;
                }
            }
        }
        let mut waiting: Vec<Vec<u8>> = used.drawn.iter().cloned().collect();
        while let Some(name) = waiting.pop() {
            let Some(form) = forms.get::<Stream<'a>>(&name) else {
                continue;
            };
            let is_form = form
                .dict()
                .get::<Name<'a>>("Subtype")
                .is_some_and(|kind| kind.as_ref() == b"Form");
            if !is_form || !seen.insert(form.obj_id()) {
                continue;
            }
            let more = if let Some(own) = form.dict().get::<Dict<'a>>("Resources") {
                self.form(&form, &own, depth)?.1
            } else {
                let mut more = Used::default();
                self.read(&form, &mut more)?;
                more
            };
            loose.add(&more);
            waiting.extend(used.add(&more));
        }
        Ok((used, loose))
    }
}
