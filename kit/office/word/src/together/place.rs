use std::sync::Arc;

use office_bridge::together::line::{cuts_at_edges, kept, moved};
use wordcraft_engine::doc::{Block, Blocks, Document, Path, Pos};

use super::flat::{Item, apart, differing, flat, same_item};

type Spot = (Vec<u32>, usize);

fn size(item: &Item) -> usize {
    match item {
        Item::Letter(letter, ..) => letter.len_utf8(),
        _ => 0,
    }
}

fn into_items(blocks: &[Arc<Block>], block: usize, off: usize) -> usize {
    let items = flat(blocks);
    let mut at = 0;
    let mut left = block;
    while left > 0 && at < items.len() {
        left -= usize::from(!matches!(items[at], Item::Letter(..)));
        at += 1;
    }
    let mut passed = 0;
    while passed < off && at < items.len() && size(&items[at]) > 0 {
        passed += size(&items[at]);
        at += 1;
    }
    at
}

fn out_of_items(items: &[Item], at: usize) -> (usize, usize) {
    let (mut block, mut off) = (0, 0);
    for item in &items[..at.min(items.len())] {
        if let Item::Letter(letter, ..) = item {
            off += letter.len_utf8();
        } else {
            block += 1;
            off = 0;
        }
    }
    (block, off)
}

fn number(at: usize) -> u32 {
    u32::try_from(at).unwrap_or(u32::MAX)
}

fn index(at: u32) -> usize {
    usize::try_from(at).unwrap_or(usize::MAX)
}

fn inside(old: &Block, new: &Block, path: &[u32], off: usize) -> Option<Spot> {
    let (Block::Table(old), Block::Table(new)) = (old, new) else {
        return None;
    };
    let [row, cell, rest @ ..] = path else {
        return None;
    };
    let cell_of = |table: &'_ wordcraft_engine::doc::Table| -> Option<Blocks> {
        let row = table.rows.get(index(*row))?;
        Some(row.cells.get(index(*cell))?.blocks.clone())
    };
    let (mut path, off) = in_blocks(&cell_of(old)?, &cell_of(new)?, rest, off)?;
    path.splice(0..0, [*row, *cell]);
    Some((path, off))
}

fn in_blocks(old: &Blocks, new: &Blocks, path: &[u32], off: usize) -> Option<Spot> {
    let [block, rest @ ..] = path else {
        return None;
    };
    let block = index(*block);
    let found = differing(old, new);
    let Some(cut) = found.iter().find(|cut| cut.old.contains(&block)) else {
        let mut path = path.to_vec();
        path[0] = number(kept(old.len(), &found).get(block).copied().flatten()?);
        return Some((path, off));
    };
    let (before, after) = (&old[cut.old.clone()], &new[cut.new.clone()]);
    let (before_items, after_items) = (flat(before), flat(after));
    let steps = cuts_at_edges(&before_items, &after_items, same_item, apart);
    if rest.is_empty() {
        let at = into_items(before, block - cut.old.start, off);
        let (block, off) = out_of_items(&after_items, moved(&steps, at));
        return Some((vec![number(cut.new.start + block)], off));
    }
    let at = into_items(before, block - cut.old.start, 0);
    let to = kept(before_items.len(), &steps)
        .get(at)
        .copied()
        .flatten()?;
    let to = cut.new.start + out_of_items(&after_items, to).0;
    let (mut path, off) = inside(&old[block], new.get(to)?, rest, off)?;
    path.insert(0, number(to));
    Some((path, off))
}

pub fn moved_place(old: &Document, new: &Document, place: &Pos) -> Pos {
    let found = old
        .story(place.story)
        .zip(new.story(place.story))
        .and_then(|(old, new)| in_blocks(old, new, &place.path.0, place.off))
        .map(|(path, off)| Pos::new(place.story, Path(path), off));
    new.clamp(&found.unwrap_or_else(|| place.clone()))
}
