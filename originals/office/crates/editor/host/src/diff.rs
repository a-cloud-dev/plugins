use std::sync::Arc;
use wordcraft_engine::doc::{Block, Table};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Blocks,
    Rows,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit {
    None,
    Unknown,
    Text {
        path: Vec<u32>,
        start: usize,
        removed: usize,
        added: usize,
    },
    Split {
        path: Vec<u32>,
        at: usize,
    },
    Merge {
        path: Vec<u32>,
        at: usize,
    },
    Splice {
        level: Level,
        container: Vec<u32>,
        at: usize,
        removed: usize,
        added: usize,
    },
}

fn same(a: &Arc<Block>, b: &Arc<Block>) -> bool {
    Arc::ptr_eq(a, b) || a == b
}

struct Window {
    start: usize,
    removed: usize,
    added: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Hint {
    pub path: Vec<u32>,
    pub after: bool,
}

impl Hint {
    fn index_at(&self, container: &[u32]) -> Option<usize> {
        if !self.path.starts_with(container) {
            return None;
        }
        self.path.get(container.len()).map(|i| *i as usize)
    }
}

fn window<T>(
    a: &[T],
    b: &[T],
    equal: impl Fn(&T, &T) -> bool,
    slide: Option<(usize, bool)>,
) -> Window {
    let prefix = a.iter().zip(b).take_while(|(x, y)| equal(x, y)).count();
    let room = a.len().min(b.len()) - prefix;
    let suffix = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take(room)
        .take_while(|(x, y)| equal(x, y))
        .count();
    let mut found = Window {
        start: prefix,
        removed: a.len() - prefix - suffix,
        added: b.len() - prefix - suffix,
    };
    if (found.removed == 0) != (found.added == 0)
        && let Some((index, after)) = slide
    {
        let whole = a
            .iter()
            .rev()
            .zip(b.iter().rev())
            .take_while(|(x, y)| equal(x, y))
            .count();
        let leftmost = a.len().min(b.len()).saturating_sub(whole);
        let target = if found.added > 0 {
            index + usize::from(after)
        } else {
            index
        };
        found.start = target.clamp(leftmost.min(prefix), prefix);
    }
    found
}

fn text_edit(path: Vec<u32>, a: &str, b: &str) -> Edit {
    if a == b {
        return Edit::None;
    }
    let prefix: usize = a
        .chars()
        .zip(b.chars())
        .take_while(|(x, y)| x == y)
        .map(|(c, _)| c.len_utf8())
        .sum();
    let (rest_a, rest_b) = (
        a.get(prefix..).unwrap_or_default(),
        b.get(prefix..).unwrap_or_default(),
    );
    let tail: usize = rest_a
        .chars()
        .rev()
        .zip(rest_b.chars().rev())
        .take_while(|(x, y)| x == y)
        .map(|(c, _)| c.len_utf8())
        .sum();
    Edit::Text {
        path,
        start: prefix,
        removed: rest_a.len() - tail,
        added: rest_b.len() - tail,
    }
}

fn child(container: &[u32], index: usize) -> Vec<u32> {
    let mut path = container.to_vec();
    path.push(u32::try_from(index).unwrap_or(u32::MAX));
    path
}

fn one_to_one(a: &Block, b: &Block, path: Vec<u32>, hint: &Hint) -> Edit {
    match (a, b) {
        (Block::Para(x), Block::Para(y)) => text_edit(path, &x.text, &y.text),
        (Block::Table(x), Block::Table(y)) => table_edit(x, y, path, hint),
        _ => Edit::Unknown,
    }
}

fn table_edit(a: &Table, b: &Table, table: Vec<u32>, hint: &Hint) -> Edit {
    let w = window(
        &a.rows,
        &b.rows,
        |x, y| x == y,
        hint.index_at(&table).map(|i| (i, hint.after)),
    );
    match (w.removed, w.added) {
        (0, 0) => Edit::None,
        (1, 1) => {
            let (ra, rb) = (&a.rows[w.start], &b.rows[w.start]);
            let cells = window(&ra.cells, &rb.cells, |x, y| x == y, None);
            if (cells.removed, cells.added) != (1, 1) {
                return if (cells.removed, cells.added) == (0, 0) {
                    Edit::None
                } else {
                    Edit::Unknown
                };
            }
            let mut cell = child(&table, w.start);
            cell.push(u32::try_from(cells.start).unwrap_or(u32::MAX));
            blocks_edit(
                &ra.cells[cells.start].blocks,
                &rb.cells[cells.start].blocks,
                &cell,
                hint,
            )
        }
        _ => Edit::Splice {
            level: Level::Rows,
            container: table,
            at: w.start,
            removed: w.removed,
            added: w.added,
        },
    }
}

pub fn blocks_edit(a: &[Arc<Block>], b: &[Arc<Block>], container: &[u32], hint: &Hint) -> Edit {
    let w = window(
        a,
        b,
        same,
        hint.index_at(container).map(|i| (i, hint.after)),
    );
    let (x, y) = (a.get(w.start), b.get(w.start));
    match (w.removed, w.added) {
        (0, 0) => Edit::None,
        (1, 1) => match (x, y) {
            (Some(x), Some(y)) => one_to_one(x, y, child(container, w.start), hint),
            _ => Edit::Unknown,
        },
        (1, 2) => split_or_splice(a, b, container, &w),
        (2, 1) => merge_or_splice(a, b, container, &w),
        _ => splice(container, &w),
    }
}

fn splice(container: &[u32], w: &Window) -> Edit {
    Edit::Splice {
        level: Level::Blocks,
        container: container.to_vec(),
        at: w.start,
        removed: w.removed,
        added: w.added,
    }
}

fn paragraph(blocks: &[Arc<Block>], index: usize) -> Option<&str> {
    blocks
        .get(index)
        .and_then(|b| b.as_para())
        .map(|p| p.text.as_str())
}

fn split_or_splice(a: &[Arc<Block>], b: &[Arc<Block>], container: &[u32], w: &Window) -> Edit {
    let whole = paragraph(a, w.start);
    let (first, second) = (paragraph(b, w.start), paragraph(b, w.start + 1));
    match (whole, first, second) {
        (Some(all), Some(f), Some(s)) if all.len() == f.len() + s.len() && all.starts_with(f) => {
            Edit::Split {
                path: child(container, w.start),
                at: f.len(),
            }
        }
        _ => splice(container, w),
    }
}

fn merge_or_splice(a: &[Arc<Block>], b: &[Arc<Block>], container: &[u32], w: &Window) -> Edit {
    let (first, second, whole) = (
        paragraph(a, w.start),
        paragraph(a, w.start + 1),
        paragraph(b, w.start),
    );
    match (first, second, whole) {
        (Some(f), Some(s), Some(all)) if all.len() == f.len() + s.len() && all.starts_with(f) => {
            Edit::Merge {
                path: child(container, w.start),
                at: f.len(),
            }
        }
        _ => splice(container, w),
    }
}
