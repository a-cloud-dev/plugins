use std::sync::Arc;

use office_bridge::together::line::moved;
use office_bridge::together::weave::{By, landed, lined, stretch_of};
use wordcraft_engine::doc::{Block, Blocks, Document, Path, Pos};

use super::flat::{
    Item, apart, flat, region, same_block, same_cell, same_item, same_row, twin_item,
};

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

fn line_of<T>(old: &[T], new: &[T], same: impl Fn(&T, &T) -> bool, at: usize) -> usize {
    moved(&lined(old, new, same), at).min(new.len().saturating_sub(1))
}

fn inside(old: &Block, new: &Block, path: &[u32], off: usize) -> Option<Spot> {
    let (Block::Table(old), Block::Table(new)) = (old, new) else {
        return None;
    };
    let [row, cell, rest @ ..] = path else {
        return None;
    };
    let was = old.rows.get(index(*row))?;
    let row = line_of(&old.rows, &new.rows, same_row, index(*row));
    let now = new.rows.get(row)?;
    let held = was.cells.get(index(*cell))?;
    let cell = line_of(&was.cells, &now.cells, same_cell, index(*cell));
    let (old, new) = (&held.blocks, &now.cells.get(cell)?.blocks);
    let (mut path, off) = in_blocks([old, new, old], new, rest, off)?;
    path.splice(0..0, [number(row), number(cell)]);
    Some((path, off))
}

fn in_blocks(
    [base, theirs, mine]: [&Blocks; 3],
    new: &Blocks,
    path: &[u32],
    off: usize,
) -> Option<Spot> {
    let [block, rest @ ..] = path else {
        return None;
    };
    let block = index(*block);
    let many = |[base, theirs, mine]: [&[Arc<Block>]; 3]| {
        region(base, theirs, mine).map_or(mine.len(), |blocks| blocks.len())
    };
    let (part, before) = stretch_of([base, theirs, mine], same_block, many, block)?;
    let within = block - part.mine.start;
    if matches!(part.by, By::Nobody | By::Me) {
        let mut path = path.to_vec();
        path[0] = number(before + within);
        return Some((path, off));
    }
    let own = &mine[part.mine];
    let [base, theirs, items] = [&base[part.base], &theirs[part.theirs], own].map(flat);
    let at = into_items(own, within, if rest.is_empty() { off } else { 0 });
    let to = landed([&base, &theirs, &items], (same_item, twin_item), apart, at);
    let after = new.get(before..)?;
    let (step, there) = out_of_items(&flat(&after[..after.len().min(to + 1)]), to);
    let to = before + step;
    if rest.is_empty() {
        return Some((vec![number(to)], there));
    }
    let (mut path, off) = inside(&own[within], new.get(to)?, rest, off)?;
    path.insert(0, number(to));
    Some((path, off))
}

pub fn found_place(sides: [&Document; 3], new: &Document, place: &Pos) -> Option<Pos> {
    let [base, theirs, mine] = sides.map(|side| side.story(place.story));
    let found = mine.zip(new.story(place.story)).and_then(|(mine, new)| {
        let (base, theirs) = base.zip(theirs).unwrap_or((mine, new));
        in_blocks([base, theirs, mine], new, &place.path.0, place.off)
    });
    found.map(|(path, off)| new.clamp(&Pos::new(place.story, Path(path), off)))
}

pub fn moved_place(sides: [&Document; 3], new: &Document, place: &Pos) -> Pos {
    found_place(sides, new, place).unwrap_or_else(|| new.clamp(place))
}
