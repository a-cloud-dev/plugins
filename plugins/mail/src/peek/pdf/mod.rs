mod font;
mod objects;
mod page;
mod token;

use std::collections::HashSet;

use objects::Objects;
use page::Reader;
use token::{is_named, references, value};

use super::packed::Room;

const DEEPEST: usize = 20;
const MOST_PAGES: usize = 500;

struct Page<'a> {
    dict: &'a [u8],
    resources: &'a [u8],
}

fn gather<'a>(
    objects: &'a Objects<'_>,
    id: u32,
    resources: &'a [u8],
    depth: usize,
    all: &mut Vec<Page<'a>>,
    seen: &mut HashSet<u32>,
) {
    let Some(dict) = objects.dict(id) else {
        return;
    };
    if depth > DEEPEST || !seen.insert(id) || all.len() >= MOST_PAGES {
        return;
    }
    let resources = objects.inside(dict, b"Resources").unwrap_or(resources);
    match objects.inside(dict, b"Kids") {
        Some(kids) => {
            for kid in references(kids) {
                gather(objects, kid, resources, depth + 1, all, seen);
            }
        }
        None if is_named(value(dict, b"Type"), b"Page") => all.push(Page { dict, resources }),
        None => {}
    }
}

pub fn text(bytes: &[u8], mut room: Room, most: usize) -> Option<String> {
    let is_locked = |tail: &[u8]| tail.windows(8).any(|some| some == b"/Encrypt");
    if is_locked(&bytes[bytes.len().saturating_sub(4096)..]) {
        return None;
    }
    let objects = Objects::read(bytes, &mut room);
    let root = value(objects.named(b"Catalog")?, b"Pages").map(references)?;
    let mut pages = Vec::new();
    gather(
        &objects,
        *root.first()?,
        &[],
        0,
        &mut pages,
        &mut HashSet::new(),
    );
    let mut reader = Reader::new(&objects, room, most);
    for page in pages {
        let content = value(page.dict, b"Contents").map(|found| {
            let direct = references(found);
            match direct.first() {
                Some(id) if !objects.is_stream(*id) => references(objects.resolved(found)),
                _ => direct,
            }
        });
        let mut all = Vec::new();
        for id in content.unwrap_or_default() {
            all.extend(objects.stream(id, &mut reader.room).unwrap_or_default());
            all.push(b'\n');
        }
        reader.read(&all, page.resources, 0);
        if reader.is_full() {
            break;
        }
        reader.out.push('\n');
    }
    Some(reader.out)
}
