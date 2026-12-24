mod blocks;

use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};
use mailcraft_html::{MAX_INPUT, parse, text_blocks};

pub use blocks::linked;
use blocks::{Drawing, Picture};

use crate::mime::{self, Part};

const AT_ONCE: u32 = 256 * 1024;

pub struct Drawn {
    pub blocks: Vec<Value>,
    pub pictures: Vec<usize>,
    pub hidden: usize,
    pub is_cut: bool,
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

pub fn html_of(blob: &Blob, shape: &Part) -> Result<Option<(String, bool)>> {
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
        let (text, is_long) = words(blob, part, MAX_INPUT.saturating_sub(all.len()))?;
        is_cut |= is_long;
        all.push_str(&match part.kind == "text/html" {
            true => text,
            false => mailcraft_html::from_text(&text),
        });
    }
    Ok(Some((all, is_cut)))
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
        let (text, is_long) = words(blob, part, if is_html { MAX_INPUT } else { left })?;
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

pub fn draw(blob: &Blob, shape: &Part) -> Result<Drawn> {
    let files = mime::bodies(shape).files;
    let (found, is_long) = match html_of(blob, shape)? {
        Some((html, is_long)) => (parse(&html), is_long),
        None => {
            let (text, is_long) = text_of(blob, shape, MAX_INPUT)?;
            (text_blocks(&text), is_long)
        }
    };
    let pictures = std::cell::RefCell::new(Vec::new());
    let hidden = std::cell::Cell::new(0);
    let address = |picture: Picture<'_>| match picture {
        Picture::Inline(id) => {
            let index = files
                .iter()
                .position(|part| part.id.as_deref() == Some(id))?;
            let mut pictures = pictures.borrow_mut();
            if !pictures.contains(&index) {
                pictures.push(index);
            }
            Some(json!(index))
        }
        Picture::Remote => {
            hidden.set(hidden.get() + 1);
            None
        }
    };
    let mut drawing = Drawing::new(&address);
    let blocks = drawing.blocks(&found);
    let is_cut = is_long || drawing.cut;
    Ok(Drawn {
        blocks,
        pictures: pictures.take(),
        hidden: hidden.get(),
        is_cut,
    })
}

#[cfg(test)]
mod tests;
