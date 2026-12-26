use mail_parser::Encoding;
use mail_parser::decoders::html::html_to_text;

use super::scan::Part;
use super::{charset, flowed};

pub struct Decoder {
    encoding: Encoding,
    rest: Vec<u8>,
}

fn encoding_of(part: &Part) -> Encoding {
    match part.encoding.as_str() {
        "base64" => Encoding::Base64,
        "quoted-printable" => Encoding::QuotedPrintable,
        _ => Encoding::None,
    }
}

const NONE: u16 = 1 << 15;
const BROKEN: u32 = 1 << 31;
const VALUES: [u16; 256] = values();
static PAIRS: [u16; 65_536] = pairs();

const fn values() -> [u16; 256] {
    let letters = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut all = [NONE; 256];
    let mut at = 0;
    while at < letters.len() {
        all[letters[at] as usize] = at as u16;
        at += 1;
    }
    all
}

const fn pairs() -> [u16; 65_536] {
    let mut all = [NONE; 65_536];
    let mut at = 0;
    while at < all.len() {
        let (first, second) = (VALUES[at & 255], VALUES[at >> 8]);
        if first != NONE && second != NONE {
            all[at] = first << 6 | second;
        }
        at += 1;
    }
    all
}

fn is_letter(byte: u8) -> bool {
    VALUES[usize::from(byte)] != NONE
}

fn joined(four: &[u8; 4]) -> u32 {
    let all = u32::from_le_bytes(*four) as usize;
    let (first, second) = (PAIRS[all & 65_535], PAIRS[all >> 16]);
    u32::from(first) << 12 | u32::from(second) | u32::from(first | second) >> 15 << 31
}

fn split(all: u32) -> [u8; 3] {
    let [_, a, b, c] = all.to_be_bytes();
    [a, b, c]
}

fn twelve(from: &[u8; 16]) -> Option<[u32; 3]> {
    let (fours, _) = from.as_chunks::<4>();
    let (a, b) = (joined(&fours[0]), joined(&fours[1]));
    let (c, d) = (joined(&fours[2]), joined(&fours[3]));
    let words = [a << 8 | b >> 16, b << 16 | c >> 8, c << 24 | d];
    ((a | b | c | d) < BROKEN).then_some(words)
}

fn run(from: &[u8], to: &mut [u8]) -> usize {
    let mut done = 0;
    let (blocks, _) = from.as_chunks::<16>();
    for (to, block) in to.as_chunks_mut::<12>().0.iter_mut().zip(blocks) {
        let Some(words) = twelve(block) else {
            break;
        };
        let (fours, _) = to.as_chunks_mut::<4>();
        for (four, word) in fours.iter_mut().zip(words) {
            *four = word.to_be_bytes();
        }
        done += 4;
    }
    let (fours, _) = from[done * 4..].as_chunks::<4>();
    let (threes, _) = to[done * 3..].as_chunks_mut::<3>();
    for (to, four) in threes.iter_mut().zip(fours) {
        let all = joined(four);
        if all >= BROKEN {
            break;
        }
        *to = split(all);
        done += 1;
    }
    done
}

impl Decoder {
    pub fn new(part: &Part) -> Self {
        Self {
            encoding: encoding_of(part),
            rest: Vec::new(),
        }
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Vec<u8> {
        match self.encoding {
            Encoding::None => bytes.to_vec(),
            Encoding::Base64 => self.unpacked(bytes),
            Encoding::QuotedPrintable => {
                self.rest.extend_from_slice(bytes);
                let end = self.rest.iter().rposition(|byte| *byte == b'\n');
                self.decoded(end.map_or(0, |at| at + 1))
            }
        }
    }

    fn unpacked(&mut self, bytes: &[u8]) -> Vec<u8> {
        let mut out = vec![0; (bytes.len() + self.rest.len()) / 4 * 3];
        let (mut place, mut end) = (0, 0);
        while place < bytes.len() {
            if self.rest.is_empty() {
                let done = run(&bytes[place..], &mut out[end..]);
                place += done * 4;
                end += done * 3;
            }
            while let Some(byte) = bytes.get(place) {
                place += 1;
                if is_letter(*byte) {
                    self.rest.push(*byte);
                }
                let Ok(four) = <[u8; 4]>::try_from(self.rest.as_slice()) else {
                    let next = bytes.get(place).copied();
                    match self.rest.is_empty() && next.is_some_and(is_letter) {
                        true => break,
                        false => continue,
                    }
                };
                out[end..end + 3].copy_from_slice(&split(joined(&four)));
                end += 3;
                self.rest.clear();
            }
        }
        out.truncate(end);
        out
    }

    pub fn finish(&mut self) -> Vec<u8> {
        if !matches!(self.encoding, Encoding::Base64) {
            return self.decoded(self.rest.len());
        }
        let known = self.rest.len();
        self.rest.resize(4, b'A');
        let four = std::mem::take(&mut self.rest);
        let four = <[u8; 4]>::try_from(four).unwrap_or_default();
        let mut out = split(joined(&four)).to_vec();
        out.truncate(known.saturating_sub(1));
        out
    }

    fn decoded(&mut self, end: usize) -> Vec<u8> {
        let ready: Vec<u8> = self.rest.drain(..end).collect();
        self.encoding.decode(&ready).into_owned()
    }
}

pub fn html_as_text(html: &str) -> String {
    html_to_text(html)
}

pub fn text_of(part: &Part, raw: &[u8]) -> String {
    let mut decoder = Decoder::new(part);
    let mut bytes = decoder.feed(raw);
    bytes.extend(decoder.finish());
    let given = part.param("charset").map(str::to_owned);
    let inside = || match part.kind.as_str() {
        "text/html" => charset::named_inside(&bytes),
        _ => None,
    };
    let text = charset::text(given.or_else(inside).as_deref(), &bytes);
    let text = text
        .replace("\r\n", "\n")
        .replace(['\0', '\u{202d}', '\u{202e}'], "");
    let says = |name: &str, wanted: &str| {
        let found = part.param(name);
        found.is_some_and(|found| found.eq_ignore_ascii_case(wanted))
    };
    match part.kind == "text/plain" && says("format", "flowed") {
        true => flowed::joined(&text, says("delsp", "yes")),
        false => text,
    }
}
