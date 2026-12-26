mod blocks;

use std::cell::{Cell, RefCell};

use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};
use mailcraft_html::{Block, BlockKind, parse, text_blocks};

pub use blocks::linked;
use blocks::{Drawing, Picture};

use crate::mime::{self, Part};

const AT_ONCE: u32 = 256 * 1024;
pub const ROOM: usize = 220_000;
pub const LONGEST_HTML: usize = 440_000;
const SHORTEST_HTML: usize = 100_000;

pub struct Drawn {
    pub blocks: Vec<Value>,
    pub pictures: Vec<usize>,
    pub hidden: usize,
    pub is_cut: bool,
    pub read: usize,
}

fn cut(text: &mut String, room: usize) -> bool {
    let is_long = text.len() > room;
    text.truncate(text.floor_char_boundary(room));
    is_long
}

pub fn words(blob: &Blob, part: &Part, room: usize) -> Result<(String, bool)> {
    let most = part.size().min(room as u64 * 3);
    let mut raw = Vec::new();
    while (raw.len() as u64) < most {
        let left = u32::try_from(most - raw.len() as u64).unwrap_or(AT_ONCE);
        let some = blob.read(part.body + raw.len() as u64, left.min(AT_ONCE))?;
        if some.is_empty() {
            break;
        }
        raw.extend(some);
    }
    let mut text = mime::text_of(part, &raw);
    let is_long = cut(&mut text, room) || most < part.size();
    Ok((text, is_long))
}

struct Html {
    text: String,
    blocks: Vec<Block>,
    is_cut: bool,
}

pub fn html_of(blob: &Blob, shape: &Part, most: usize) -> Result<Option<(String, bool)>> {
    let found = read_html(blob, shape, most)?;
    Ok(found.map(|found| (found.text, found.is_cut)))
}

fn read_html(blob: &Blob, shape: &Part, most: usize) -> Result<Option<Html>> {
    let found = mime::bodies(shape);
    if !found.html.iter().any(|part| part.kind == "text/html") {
        return Ok(None);
    }
    let mut all = String::new();
    let mut is_cut = false;
    let shown = found
        .html
        .iter()
        .filter(|part| part.kind.starts_with("text/"));
    for part in shown {
        let (text, is_long) = words(blob, part, most.saturating_sub(all.len()))?;
        is_cut |= is_long;
        all.push_str(&match part.kind == "text/html" {
            true => text,
            false => mailcraft_html::from_text(&text),
        });
    }
    let blocks = parse(&all);
    let is_empty = blocks.iter().all(is_blank);
    let has_words = found.plain.iter().any(|part| part.kind == "text/plain");
    match is_empty && has_words {
        true => Ok(None),
        false => Ok(Some(Html {
            text: all,
            blocks,
            is_cut,
        })),
    }
}

fn html_for(room: usize) -> usize {
    (room * 2).clamp(SHORTEST_HTML, LONGEST_HTML)
}

fn is_blank(block: &Block) -> bool {
    let is_words = !matches!(
        block.kind,
        BlockKind::Image { .. } | BlockKind::Table(_) | BlockKind::Rule
    );
    is_words && block.spans.iter().all(|span| span.text.trim().is_empty())
}

pub fn text_of(blob: &Blob, shape: &Part, room: usize) -> Result<(String, bool)> {
    let mut all = String::new();
    let mut is_cut = false;
    let found = mime::bodies(shape);
    for part in found
        .plain
        .iter()
        .filter(|part| part.kind.starts_with("text/"))
    {
        let left = room.saturating_sub(all.len());
        let is_html = part.kind == "text/html";
        let (text, is_long) = words(blob, part, if is_html { html_for(left) } else { left })?;
        if !all.is_empty() {
            all.push('\n');
        }
        all.push_str(&match is_html {
            true => mailcraft_html::to_text(&text),
            false => text,
        });
        is_cut |= is_long;
    }
    is_cut |= cut(&mut all, room);
    Ok((all, is_cut))
}

pub fn draw(blob: &Blob, shape: &Part, most: usize, html: usize) -> Result<Drawn> {
    let files = mime::bodies(shape).files;
    let (found, is_long, read) = match read_html(blob, shape, html)? {
        Some(html) => (html.blocks, html.is_cut, html.text.len()),
        None => {
            let (text, is_long) = text_of(blob, shape, html)?;
            (text_blocks(&text), is_long, text.len())
        }
    };
    let mut room = most;
    loop {
        let mut drawn = drawn(&found, &files, room);
        drawn.is_cut |= is_long;
        drawn.read = read;
        let size: usize = drawn.blocks.iter().map(|one| one.to_string().len()).sum();
        if size <= most {
            return Ok(drawn);
        }
        room /= 2;
    }
}

fn drawn(found: &[Block], files: &[&Part], room: usize) -> Drawn {
    let pictures = RefCell::new(Vec::new());
    let hidden = Cell::new(0);
    let address = |picture: Picture<'_>| match picture {
        Picture::Inline(id) => {
            let mut all = files.iter();
            let index = all.position(|part| part.id.as_deref() == Some(id))?;
            let mut pictures = pictures.borrow_mut();
            if !pictures.contains(&index) {
                pictures.push(index);
            }
            Some(json!(index + 1))
        }
        Picture::Remote => {
            hidden.set(hidden.get() + 1);
            None
        }
    };
    let mut drawing = Drawing::new(&address, room);
    let blocks = drawing.blocks(found);
    let is_cut = drawing.cut;
    Drawn {
        blocks,
        pictures: pictures.take(),
        hidden: hidden.get(),
        is_cut,
        read: 0,
    }
}

#[cfg(test)]
mod tests;
