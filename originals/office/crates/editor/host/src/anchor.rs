use crate::diff::{Edit, Level};
use serde::{Deserialize, Serialize};
use wordcraft_engine::doc::{Document, Path, Pos, StoryRef};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anchor {
    pub anchor: Pos,
    pub focus: Pos,
}

#[derive(Clone, Debug)]
pub struct Applied {
    pub seq: i64,
    pub author: String,
    pub edit: Edit,
}

fn shifted(index: u32, at: usize, removed: usize, added: usize) -> Option<u32> {
    let index = index as usize;
    if index < at {
        Some(index as u32)
    } else if index >= at + removed {
        u32::try_from(index + added - removed).ok()
    } else {
        None
    }
}

fn through_splice(
    pos: &Pos,
    level: Level,
    container: &[u32],
    at: usize,
    removed: usize,
    added: usize,
) -> Pos {
    let n = container.len();
    let path = &pos.path.0;
    if path.len() <= n || path.get(..n) != Some(container) {
        return pos.clone();
    }
    let _ = level;
    let Some(index) = path.get(n).copied() else {
        return pos.clone();
    };
    match shifted(index, at, removed, added) {
        Some(moved) => {
            let mut next = path.clone();
            if let Some(slot) = next.get_mut(n) {
                *slot = moved;
            }
            Pos {
                story: pos.story,
                path: Path(next),
                off: pos.off,
            }
        }
        None => {
            let mut next = container.to_vec();
            next.push(u32::try_from(at).unwrap_or(0));
            Pos {
                story: pos.story,
                path: Path(next),
                off: 0,
            }
        }
    }
}

fn through_text(pos: &Pos, start: usize, removed: usize, added: usize) -> usize {
    if pos.off < start {
        pos.off
    } else if pos.off == start && removed == 0 {
        pos.off + added
    } else if pos.off < start + removed {
        start
    } else {
        pos.off + added - removed
    }
}

pub fn map_pos(pos: &Pos, edit: &Edit) -> Pos {
    if pos.story != StoryRef::Body {
        return pos.clone();
    }
    match edit {
        Edit::None | Edit::Unknown => pos.clone(),
        Edit::Text {
            path,
            start,
            removed,
            added,
        } if pos.path.0 == *path => Pos {
            off: through_text(pos, *start, *removed, *added),
            ..pos.clone()
        },
        Edit::Text { .. } => pos.clone(),
        Edit::Split { path, at } => split(pos, path, *at),
        Edit::Merge { path, at } => merge(pos, path, *at),
        Edit::Splice {
            level,
            container,
            at,
            removed,
            added,
        } => through_splice(pos, *level, container, *at, *removed, *added),
    }
}

fn parent(path: &[u32]) -> &[u32] {
    path.split_last().map_or(&[], |(_, rest)| rest)
}

fn index_of(path: &[u32]) -> usize {
    path.last().copied().unwrap_or(0) as usize
}

fn split(pos: &Pos, path: &[u32], at: usize) -> Pos {
    if pos.path.0 == path && pos.off >= at {
        let mut next = path.to_vec();
        if let Some(last) = next.last_mut() {
            *last += 1;
        }
        return Pos {
            story: pos.story,
            path: Path(next),
            off: pos.off - at,
        };
    }
    if pos.path.0 == path {
        return pos.clone();
    }
    through_splice(pos, Level::Blocks, parent(path), index_of(path) + 1, 0, 1)
}

fn merge(pos: &Pos, path: &[u32], at: usize) -> Pos {
    let mut second = path.to_vec();
    if let Some(last) = second.last_mut() {
        *last += 1;
    }
    if pos.path.0 == second {
        return Pos {
            story: pos.story,
            path: Path(path.to_vec()),
            off: pos.off + at,
        };
    }
    if pos.path.0 == path {
        return pos.clone();
    }
    through_splice(pos, Level::Blocks, parent(path), index_of(path) + 1, 1, 0)
}

pub fn map_anchor(anchor: &Anchor, edit: &Edit) -> Anchor {
    Anchor {
        anchor: map_pos(&anchor.anchor, edit),
        focus: map_pos(&anchor.focus, edit),
    }
}

pub fn through_concurrent(
    anchor: Anchor,
    applied: &[Applied],
    base_seq: i64,
    author: &str,
    doc: &Document,
) -> Anchor {
    let mapped = applied
        .iter()
        .filter(|a| a.seq > base_seq && a.author != author)
        .fold(anchor, |at, a| map_anchor(&at, &a.edit));
    Anchor {
        anchor: doc.clamp(&mapped.anchor),
        focus: doc.clamp(&mapped.focus),
    }
}
