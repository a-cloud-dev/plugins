use super::packed::{Archive, Room};
use super::xml::{Piece, has, pieces, plain};

const MOST_SHEETS: usize = 20;

struct Words {
    text: &'static [u8],
    ends: &'static [&'static [u8]],
    tabs: &'static [&'static [u8]],
}

const WORD: Words = Words {
    text: b"w:t",
    ends: &[b"w:p", b"w:br"],
    tabs: &[b"w:tab"],
};
const SLIDE: Words = Words {
    text: b"a:t",
    ends: &[b"a:p", b"a:br"],
    tabs: &[],
};
const OPEN: Words = Words {
    text: b"",
    ends: &[b"text:p", b"text:h", b"text:line-break"],
    tabs: &[b"text:tab", b"text:s"],
};

fn told(xml: &[u8], words: &Words, most: usize, out: &mut String) {
    let mut is_text = words.text.is_empty();
    for piece in pieces(xml) {
        if out.len() > most {
            return;
        }
        match piece {
            Piece::Open(name, _, false) if name == words.text => is_text = true,
            Piece::Close(name) if name == words.text => is_text = false,
            Piece::Open(name, _, true) | Piece::Close(name) if words.ends.contains(&name) => {
                out.push('\n');
            }
            Piece::Open(name, _, true) | Piece::Close(name) if words.tabs.contains(&name) => {
                out.push('\t');
            }
            Piece::Text(text) if is_text => plain(text, out),
            _ => {}
        }
    }
}

fn shared(xml: &[u8]) -> Vec<String> {
    let mut all = Vec::new();
    let mut open = String::new();
    let mut is_text = false;
    for piece in pieces(xml) {
        match piece {
            Piece::Open(b"t", _, false) => is_text = true,
            Piece::Close(b"t") => is_text = false,
            Piece::Open(b"si", _, true) | Piece::Close(b"si") => {
                all.push(std::mem::take(&mut open));
            }
            Piece::Text(text) if is_text => plain(text, &mut open),
            _ => {}
        }
    }
    all
}

fn sheet(xml: &[u8], shared: &[String], most: usize, out: &mut String) {
    let (mut is_shared, mut is_value) = (false, false);
    for piece in pieces(xml) {
        if out.len() > most {
            return;
        }
        match piece {
            Piece::Open(b"c", attributes, false) => is_shared = has(attributes, b"t=\"s\""),
            Piece::Open(b"v" | b"t", _, false) => is_value = true,
            Piece::Close(b"v" | b"t") => is_value = false,
            Piece::Close(b"c") => out.push('\t'),
            Piece::Close(b"row") => out.push('\n'),
            Piece::Text(text) if is_value && is_shared => {
                let place = std::str::from_utf8(text)
                    .ok()
                    .and_then(|text| text.trim().parse::<usize>().ok());
                if let Some(text) = place.and_then(|place| shared.get(place)) {
                    out.push_str(text);
                }
            }
            Piece::Text(text) if is_value => plain(text, out),
            _ => {}
        }
    }
}

pub fn text(bytes: &[u8], room: &mut Room, most: usize) -> Option<String> {
    let archive = Archive::open(bytes)?;
    let mut out = String::new();
    if let Some(xml) = archive.read("word/document.xml", room) {
        told(&xml, &WORD, most, &mut out);
    }
    for name in archive.numbered("ppt/slides/slide") {
        let xml = archive.read(&name, room)?;
        told(&xml, &SLIDE, most, &mut out);
    }
    let sheets = archive.numbered("xl/worksheets/sheet");
    if !sheets.is_empty() {
        let words = archive.read("xl/sharedStrings.xml", room);
        let words = shared(&words.unwrap_or_default());
        for name in sheets.iter().take(MOST_SHEETS) {
            let xml = archive.read(name, room)?;
            sheet(&xml, &words, most, &mut out);
        }
    }
    if out.is_empty()
        && let Some(xml) = archive.read("content.xml", room)
    {
        told(&xml, &OPEN, most, &mut out);
    }
    Some(out)
}
