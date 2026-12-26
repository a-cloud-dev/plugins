use std::collections::HashMap;

use cff_parser::{Table as Compact, string_by_id};
use lopdf::{Dictionary, Document, Object, Stream};

use super::encodings::{self, Table};
use super::meanings::{Meanings, code};
use super::names;
use super::tokens::{Token, Tokens};

const THOUSAND: f64 = 1000.0;

pub struct Glyph {
    pub text: String,
    pub width: f64,
    pub is_blank: bool,
}

pub struct Font {
    is_composite: bool,
    is_unicode: bool,
    codes: Option<Meanings>,
    meanings: Option<Meanings>,
    table: Table,
    widths: HashMap<u32, f64>,
    usual: Option<f64>,
}

pub fn entry<'a>(document: &'a Document, held: &'a Dictionary, key: &[u8]) -> Option<&'a Object> {
    held.get_deref(key, document).ok()
}

pub fn number(document: &Document, object: &Object) -> Option<f64> {
    let (_, object) = document.dereference(object).ok()?;
    object.as_float().ok().map(f64::from)
}

fn stream<'a>(document: &'a Document, held: &'a Dictionary, key: &[u8]) -> Option<&'a Stream> {
    entry(document, held, key)?.as_stream().ok()
}

fn meanings(found: Option<&Stream>) -> Option<Meanings> {
    Some(Meanings::read(&found?.get_plain_content().ok()?))
}

fn from_type_one(bytes: &[u8]) -> Option<Table> {
    let start = bytes.windows(9).position(|part| part == b"/Encoding")?;
    let mut tokens = Tokens::new(bytes.get(start + 9..)?);
    let mut table = vec![String::new(); 256];
    while let Some(token) = tokens.next() {
        match token {
            Token::Word(word) if word == "StandardEncoding" => return Some(encodings::standard()),
            Token::Word(word) if word == "def" || word == "readonly" => return Some(table),
            Token::Word(word) if word == "dup" => {
                let (Some(Token::Number(place)), Some(Token::Name(name))) =
                    (tokens.next(), tokens.next())
                else {
                    continue;
                };
                put(&mut table, place, &name);
            }
            _ => {}
        }
    }
    Some(table)
}

fn put(table: &mut Table, place: f64, name: &str) {
    let held = table.iter_mut().enumerate();
    let held = held.map(|(at, held)| (at as f64, held));
    if let Some((_, held)) = held.into_iter().find(|(at, _)| (at - place).abs() < 0.5) {
        *held = names::text(name).unwrap_or_default();
    }
}

fn from_compact(bytes: &[u8]) -> Option<Table> {
    let font = Compact::parse(bytes)?;
    let of = |place: u8| {
        let glyph = font.glyph_index(place)?;
        let name = string_by_id(&font, font.charset.gid_to_sid(glyph)?)?;
        names::text(name)
    };
    Some(
        (0..=255)
            .map(|place| of(place).unwrap_or_default())
            .collect(),
    )
}

fn embedded(document: &Document, font: &Dictionary) -> Option<Table> {
    let described = entry(document, font, b"FontDescriptor")?.as_dict().ok()?;
    if let Some(file) = stream(document, described, b"FontFile") {
        return from_type_one(&file.get_plain_content().ok()?);
    }
    let file = stream(document, described, b"FontFile3")?;
    from_compact(&file.get_plain_content().ok()?)
}

fn own_table(document: &Document, font: &Dictionary) -> Table {
    if let Some(table) = embedded(document, font) {
        return table;
    }
    let name = entry(document, font, b"BaseFont").and_then(|name| name.as_name_str().ok());
    let kind = entry(document, font, b"Subtype").and_then(|kind| kind.as_name_str().ok());
    match (name, kind) {
        (Some(name), _) if name.ends_with("Symbol") => encodings::symbols(),
        (Some(name), _) if name.ends_with("Dingbats") => Table::new(),
        (_, Some("TrueType")) => encodings::windows(),
        _ => encodings::standard(),
    }
}

fn table_of(document: &Document, font: &Dictionary) -> Table {
    let encoding = entry(document, font, b"Encoding");
    let named = |object: &Object| encodings::named(object.as_name_str().ok()?);
    let Some(changed) = encoding.and_then(|object| object.as_dict().ok()) else {
        return encoding
            .and_then(named)
            .unwrap_or_else(|| own_table(document, font));
    };
    let base = entry(document, changed, b"BaseEncoding").and_then(named);
    let mut table = base.unwrap_or_else(|| own_table(document, font));
    let differences =
        entry(document, changed, b"Differences").and_then(|list| list.as_array().ok());
    let mut place = 0.0;
    for one in differences.into_iter().flatten() {
        if let Some(number) = number(document, one) {
            place = number;
        } else if let Ok(name) = one.as_name_str() {
            put(&mut table, place, name);
            place += 1.0;
        }
    }
    table
}

fn simple_widths(document: &Document, font: &Dictionary) -> HashMap<u32, f64> {
    let first = entry(document, font, b"FirstChar").and_then(|first| first.as_i64().ok());
    let first = first
        .and_then(|first| u32::try_from(first).ok())
        .unwrap_or(0);
    let kind = entry(document, font, b"FontMatrix").and_then(|matrix| matrix.as_array().ok());
    let scale = kind.and_then(|matrix| number(document, matrix.first()?));
    let scale = scale.map_or(1.0, |scale| scale * THOUSAND);
    let list = entry(document, font, b"Widths").and_then(|list| list.as_array().ok());
    let list = list.into_iter().flatten();
    (first..)
        .zip(list)
        .filter_map(|(place, width)| Some((place, number(document, width)? * scale)))
        .collect()
}

fn composite_widths(document: &Document, font: &Dictionary) -> HashMap<u32, f64> {
    let mut widths = HashMap::new();
    let list = entry(document, font, b"W").and_then(|list| list.as_array().ok());
    let mut list = list.into_iter().flatten();
    let place = |object: &Object| u32::try_from(object.as_i64().ok()?).ok();
    while let Some(first) = list.next().and_then(place) {
        let Some(Ok((_, next))) = list.next().map(|next| document.dereference(next)) else {
            break;
        };
        if let Ok(run) = next.as_array() {
            let run = (first..).zip(run);
            widths.extend(run.filter_map(|(at, width)| Some((at, number(document, width)?))));
        } else if let (Some(last), Some(width)) = (place(next), list.next()) {
            let width = number(document, width).unwrap_or(THOUSAND);
            widths.extend((first..=last.min(0xffff)).map(|at| (at, width)));
        }
    }
    widths
}

fn guessed(text: &str) -> f64 {
    match text.chars().next() {
        Some(
            'i' | 'j' | 'l' | 'I' | '.' | ',' | ';' | ':' | '\'' | '|' | '!' | ' ' | 'f' | 't',
        ) => 278.0,
        Some('r' | '(' | ')' | '-') => 333.0,
        Some('m' | 'M' | 'w' | 'W') => 830.0,
        Some(sign) if sign.is_uppercase() => 690.0,
        _ => 545.0,
    }
}

impl Font {
    pub fn read(document: &Document, font: &Dictionary) -> Self {
        let below = entry(document, font, b"DescendantFonts").and_then(|list| list.as_array().ok());
        let below = below.and_then(|list| document.dereference(list.first()?).ok());
        let below = below.and_then(|(_, below)| below.as_dict().ok());
        let encoding = entry(document, font, b"Encoding");
        let encoding = encoding.and_then(|name| name.as_name_str().ok());
        let named = encoding.unwrap_or_default();
        let (table, widths, usual) = below.map_or_else(
            || {
                let table = table_of(document, font);
                (table, simple_widths(document, font), None)
            },
            |below| {
                let usual = entry(document, below, b"DW").and_then(|usual| number(document, usual));
                let widths = composite_widths(document, below);
                (Vec::new(), widths, Some(usual.unwrap_or(THOUSAND)))
            },
        );
        Self {
            is_composite: below.is_some(),
            is_unicode: named.contains("UCS2") || named.contains("UTF16"),
            codes: meanings(stream(document, font, b"Encoding")),
            meanings: meanings(stream(document, font, b"ToUnicode")),
            table,
            widths,
            usual,
        }
    }

    fn length_at(&self, rest: &[u8]) -> usize {
        if !self.is_composite {
            return 1;
        }
        let codes = self.codes.as_ref();
        let length = codes.and_then(|codes| codes.length_at(rest)).unwrap_or(2);
        length.min(rest.len())
    }

    fn text_of(&self, part: &[u8]) -> String {
        let place = code(part);
        let meaning = self.meanings.as_ref();
        let meaning = meaning.and_then(|meanings| meanings.of(place));
        if let Some(text) = meaning.filter(|text| !text.trim_matches(['\0', '\u{fffd}']).is_empty())
        {
            return text;
        }
        if self.is_unicode {
            return u16::try_from(place)
                .map_or_else(|_| String::new(), |unit| String::from_utf16_lossy(&[unit]));
        }
        let held = usize::try_from(place).ok();
        let held = held.and_then(|place| self.table.get(place));
        held.cloned().unwrap_or_default()
    }

    pub fn glyphs(&self, shown: &[u8]) -> Vec<Glyph> {
        let mut glyphs = Vec::with_capacity(shown.len());
        let mut rest = shown;
        while !rest.is_empty() {
            let (part, after) = rest.split_at(self.length_at(rest));
            let text = self.text_of(part);
            let width = self.widths.get(&code(part)).copied().or(self.usual);
            glyphs.push(Glyph {
                width: width.unwrap_or_else(|| guessed(&text)) / THOUSAND,
                is_blank: part == b" ",
                text,
            });
            rest = after;
        }
        glyphs
    }
}
