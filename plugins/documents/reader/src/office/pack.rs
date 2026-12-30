use std::collections::BTreeMap;

use miniz_oxide::inflate::decompress_to_vec_with_limit;
use quick_xml::Reader;
use quick_xml::events::{BytesRef, BytesStart, Event};
use rawzip::{CompressionMethod, ZipArchive, ZipArchiveEntryWayfinder, ZipSliceArchive};

use crate::pdf::Trouble;

const LARGEST: usize = 12 * 1024 * 1024;
const MOST: usize = 24 * 1024 * 1024;
const MOST_FILES: usize = 20_000;

struct Place {
    way: ZipArchiveEntryWayfinder,
    method: CompressionMethod,
    is_locked: bool,
}

pub struct Pack {
    files: ZipSliceArchive<Vec<u8>>,
    places: BTreeMap<String, Place>,
    left: usize,
}

impl Pack {
    pub fn open(bytes: Vec<u8>) -> Result<Self, Trouble> {
        let files = ZipArchive::from_slice(bytes).map_err(|_| Trouble::Damaged)?;
        let mut places = BTreeMap::new();
        for file in files.entries().take(MOST_FILES) {
            let file = file.map_err(|_| Trouble::Damaged)?;
            let name = String::from_utf8_lossy(file.file_path().as_ref()).into_owned();
            let place = Place {
                way: file.wayfinder(),
                method: file.compression_method(),
                is_locked: file.flags().is_encrypted(),
            };
            places.insert(name, place);
        }
        Ok(Self {
            files,
            places,
            left: MOST,
        })
    }

    pub fn has(&self, name: &str) -> bool {
        self.places.contains_key(name)
    }

    pub fn names(&self, start: &str) -> Vec<String> {
        let names = self.places.keys();
        let mut found: Vec<String> = names
            .filter(|name| name.starts_with(start) && name.ends_with(".xml"))
            .cloned()
            .collect();
        found.sort_by_key(|name| number(name));
        found
    }

    pub fn part(&mut self, name: &str) -> Result<Vec<u8>, Trouble> {
        let place = self.places.get(name).ok_or(Trouble::Damaged)?;
        if place.is_locked {
            return Err(Trouble::Locked);
        }
        let file = self.files.get_entry(place.way);
        let packed = file.map_err(|_| Trouble::Damaged)?.data();
        let most = LARGEST.min(self.left);
        let bytes = match place.method {
            CompressionMethod::STORE if packed.len() > most => return Err(Trouble::TooLarge),
            CompressionMethod::STORE => packed.to_vec(),
            CompressionMethod::DEFLATE => {
                decompress_to_vec_with_limit(packed, most).map_err(|failed| {
                    match failed.status {
                        miniz_oxide::inflate::TINFLStatus::HasMoreOutput => Trouble::TooLarge,
                        _ => Trouble::Damaged,
                    }
                })?
            }
            _ => return Err(Trouble::Damaged),
        };
        self.left -= bytes.len();
        Ok(bytes)
    }

    pub fn maybe(&mut self, name: &str) -> Result<Vec<u8>, Trouble> {
        if self.has(name) {
            self.part(name)
        } else {
            Ok(Vec::new())
        }
    }
}

fn number(name: &str) -> usize {
    let digits = name.trim_end_matches(|one: char| !one.is_ascii_digit());
    let start = digits.trim_end_matches(|one: char| one.is_ascii_digit());
    digits[start.len()..].parse().unwrap_or_default()
}

pub enum Seen<'e> {
    Open(&'e [u8], &'e BytesStart<'e>),
    Close(&'e [u8]),
    Text(&'e str),
}

pub fn walk(bytes: &[u8], mut see: impl FnMut(Seen<'_>)) -> Result<(), Trouble> {
    let mut reader = Reader::from_reader(bytes);
    loop {
        match reader.read_event().map_err(|_| Trouble::Damaged)? {
            Event::Start(tag) => see(Seen::Open(tag.name().as_ref(), &tag)),
            Event::Empty(tag) => {
                see(Seen::Open(tag.name().as_ref(), &tag));
                see(Seen::Close(tag.name().as_ref()));
            }
            Event::End(tag) => see(Seen::Close(tag.name().as_ref())),
            Event::Text(text) => {
                let text = text.decode().map_err(|_| Trouble::Damaged)?;
                see(Seen::Text(&text));
            }
            Event::GeneralRef(sign) => {
                if let Some(sign) = resolved(&sign) {
                    see(Seen::Text(sign.encode_utf8(&mut [0; 4])));
                }
            }
            Event::Eof => return Ok(()),
            _ => {}
        }
    }
}

fn resolved(sign: &BytesRef<'_>) -> Option<char> {
    if let Some(sign) = sign.resolve_char_ref().ok()? {
        return Some(sign);
    }
    match &**sign {
        b"amp" => Some('&'),
        b"lt" => Some('<'),
        b"gt" => Some('>'),
        b"quot" => Some('"'),
        b"apos" => Some('\''),
        _ => None,
    }
}

pub fn told(tag: &BytesStart<'_>, name: &[u8]) -> Option<String> {
    let mut held = tag.attributes();
    let held = held.with_checks(false).flatten();
    let found = held.filter(|one| one.key.as_ref() == name).last()?;
    let raw = std::str::from_utf8(&found.value).ok()?;
    quick_xml::escape::unescape(raw)
        .ok()
        .map(std::borrow::Cow::into_owned)
}
