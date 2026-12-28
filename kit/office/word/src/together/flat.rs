use std::mem::discriminant;
use std::sync::Arc;

use office_bridge::together::line::{Cut, cuts, kept, newest, same_letter};
use office_bridge::together::tree::merge_as;
use office_bridge::together::weave::{Woven, lined, merged, woven, woven_lines};
use office_bridge::together::{Clash, Merged};
use wordcraft_engine::doc::para::OBJ;
use wordcraft_engine::doc::{
    Block, Blocks, Cell, CharProps, InlineObject, Paragraph, Row, Run, Table,
};

const MOST_LETTERS: usize = 60_000;

#[derive(Clone)]
pub enum Item {
    Letter(char, Arc<CharProps>, Option<Arc<InlineObject>>),
    End(Arc<Paragraph>),
    Table(Arc<Block>),
}

pub fn same_block(a: &Arc<Block>, b: &Arc<Block>) -> bool {
    Arc::ptr_eq(a, b) || a == b
}

pub fn same_item(a: &Item, b: &Item) -> bool {
    match (a, b) {
        (Item::Letter(a, _, one), Item::Letter(b, _, other)) => {
            same_letter(*a, *b)
                && one.as_deref().map(discriminant) == other.as_deref().map(discriminant)
        }
        (Item::End(_), Item::End(_)) | (Item::Table(_), Item::Table(_)) => true,
        _ => false,
    }
}

pub fn twin_item(a: &Item, b: &Item) -> bool {
    match (a, b) {
        (Item::Letter(.., one), Item::Letter(.., other)) => same_item(a, b) && one == other,
        (Item::Table(a), Item::Table(b)) => same_block(a, b),
        _ => same_item(a, b),
    }
}

pub fn apart(item: &Item) -> bool {
    !matches!(item, Item::Letter(letter, ..) if letter.is_alphanumeric())
}

fn head(paragraph: &Paragraph) -> Paragraph {
    let mut head = Paragraph::new();
    head.props = paragraph.props.clone();
    head.mark = paragraph.mark.clone();
    head.section = paragraph.section.clone();
    head
}

fn letters(paragraph: &Paragraph, out: &mut Vec<Item>) {
    let mut objects = paragraph.objects.iter();
    let mut start = 0;
    for run in &paragraph.runs {
        let props = Arc::new(run.props.clone());
        let end = start + run.len;
        for letter in paragraph.text.get(start..end).unwrap_or_default().chars() {
            let object = (letter == OBJ).then(|| objects.next()).flatten();
            let object = object.map(|object| Arc::new(object.clone()));
            out.push(Item::Letter(letter, props.clone(), object));
        }
        start = end;
    }
}

pub fn flat(blocks: &[Arc<Block>]) -> Vec<Item> {
    let mut out = Vec::new();
    for block in blocks {
        match &**block {
            Block::Para(paragraph) => {
                letters(paragraph, &mut out);
                out.push(Item::End(Arc::new(head(paragraph))));
            }
            Block::Table(_) => out.push(Item::Table(block.clone())),
        }
    }
    out
}

#[derive(Default)]
struct Builder {
    blocks: Blocks,
    open: Paragraph,
}

impl Builder {
    fn letter(&mut self, letter: char, props: &CharProps, object: Option<&Arc<InlineObject>>) {
        self.open.text.push(letter);
        match self.open.runs.last_mut().filter(|run| run.props == *props) {
            Some(run) => run.len += letter.len_utf8(),
            None => self.open.runs.push(Run {
                len: letter.len_utf8(),
                props: props.clone(),
            }),
        }
        self.open
            .objects
            .extend(object.map(|object| (**object).clone()));
    }

    fn end(&mut self, head: &Paragraph) {
        let mut done = std::mem::take(&mut self.open);
        done.props = head.props.clone();
        done.mark = head.mark.clone();
        done.section = head.section.clone();
        self.blocks.push(Arc::new(Block::Para(done)));
    }

    fn put(&mut self, item: &Item) {
        match item {
            Item::Letter(letter, props, object) => self.letter(*letter, props, object.as_ref()),
            Item::End(head) => self.end(head),
            Item::Table(table) => {
                if !self.open.text.is_empty() {
                    self.end(&Paragraph::new());
                }
                self.blocks.push(table.clone());
            }
        }
    }

    fn done(mut self) -> Blocks {
        if !self.open.text.is_empty() {
            self.end(&Paragraph::new());
        }
        self.blocks
    }
}

fn both(items: [&Item; 3]) -> Merged<Item> {
    Ok(match items {
        [
            Item::Letter(x, a, one),
            Item::Letter(y, b, two),
            Item::Letter(z, c, three),
        ] => {
            let props = if Arc::ptr_eq(b, c) {
                b.clone()
            } else {
                merge_as(&**a, &**b, &**c).map(Arc::new)?
            };
            let object = match (one, two, three) {
                (Some(a), Some(b), Some(c)) => Some(Arc::new(merge_as(&**a, &**b, &**c)?)),
                _ => None,
            };
            Item::Letter(newest(*x, *y, *z), props, object)
        }
        [Item::End(a), Item::End(b), Item::End(c)] => {
            Item::End(Arc::new(merge_as(&**a, &**b, &**c)?))
        }
        [Item::Table(a), Item::Table(b), Item::Table(c)] => Item::Table(merge_tables(a, b, c)?),
        [_, _, mine] => mine.clone(),
    })
}

pub fn region(base: &[Arc<Block>], theirs: &[Arc<Block>], mine: &[Arc<Block>]) -> Merged<Blocks> {
    let texts = [base, theirs, mine].map(flat);
    if texts.iter().any(|text| text.len() > MOST_LETTERS) {
        return Err(Clash("a long stretch was changed twice".into()));
    }
    let mut out = Builder::default();
    let mut clash = None;
    woven(
        [&texts[0], &texts[1], &texts[2]],
        (same_item, twin_item),
        apart,
        |step| match step {
            Woven::Added(item) => out.put(item),
            Woven::Kept(items) => match both(items) {
                Ok(item) => out.put(&item),
                Err(found) => clash = Some(found),
            },
        },
    );
    clash.map_or_else(|| Ok(out.done()), Err)
}

pub fn merge_blocks(base: &Blocks, theirs: &Blocks, mine: &Blocks) -> Merged<Blocks> {
    let mut clash = None;
    let out = merged([base, theirs, mine], same_block, |base, theirs, mine| {
        region(base, theirs, mine).unwrap_or_else(|found| {
            clash = Some(found);
            Blocks::new()
        })
    });
    clash.map_or(Ok(out), Err)
}

pub fn same_cell(a: &Cell, b: &Cell) -> bool {
    a.blocks == b.blocks
}

pub fn same_row(a: &Row, b: &Row) -> bool {
    a.cells.len() == b.cells.len() && a.cells.iter().zip(&b.cells).all(|(a, b)| same_cell(a, b))
}

fn replaced<T: PartialEq>([base, one, other]: [&[T]; 3], same: impl Fn(&T, &T) -> bool) -> bool {
    let changed = |at: usize| match kept(base.len(), &lined(base, other, &same))[at] {
        Some(place) => other[place] != base[at],
        None => false,
    };
    let steps = lined(base, one, &same);
    let swapped = steps.into_iter().filter(|cut| !cut.new.is_empty());
    swapped.flat_map(|cut| cut.old).any(changed)
}

fn each<T: Clone + PartialEq>(
    [base, theirs, mine]: [&[T]; 3],
    same: impl Fn(&T, &T) -> bool,
    one: impl Fn(&T, &T, &T) -> Merged<T>,
) -> Merged<Vec<T>> {
    if replaced([base, theirs, mine], &same) || replaced([base, mine, theirs], &same) {
        return Err(Clash("a table was changed twice".into()));
    }
    let mut out = Ok(Vec::new());
    woven_lines([base, theirs, mine], same, |step| {
        let line = match step {
            Woven::Added(line) => Ok(line.clone()),
            Woven::Kept([a, b, c]) => one(a, b, c),
        };
        match (&mut out, line) {
            (Ok(done), Ok(line)) => done.push(line),
            (Ok(_), Err(clash)) => out = Err(clash),
            _ => {}
        }
    });
    out
}

fn merge_cells(base: &Cell, theirs: &Cell, mine: &Cell) -> Merged<Cell> {
    Ok(Cell {
        props: merge_as(&base.props, &theirs.props, &mine.props)?,
        blocks: merge_blocks(&base.blocks, &theirs.blocks, &mine.blocks)?,
        controls: merge_as(&base.controls, &theirs.controls, &mine.controls)?,
    })
}

fn merge_rows(base: &Row, theirs: &Row, mine: &Row) -> Merged<Row> {
    Ok(Row {
        props: merge_as(&base.props, &theirs.props, &mine.props)?,
        cells: each(
            [&base.cells, &theirs.cells, &mine.cells],
            same_cell,
            merge_cells,
        )?,
        controls: merge_as(&base.controls, &theirs.controls, &mine.controls)?,
    })
}

fn merge_tables(base: &Arc<Block>, theirs: &Arc<Block>, mine: &Arc<Block>) -> Merged<Arc<Block>> {
    if same_block(base, theirs) {
        return Ok(mine.clone());
    }
    if same_block(base, mine) {
        return Ok(theirs.clone());
    }
    let (Block::Table(base), Block::Table(theirs), Block::Table(mine)) =
        (&**base, &**theirs, &**mine)
    else {
        return Ok(mine.clone());
    };
    Ok(Arc::new(Block::Table(Table {
        props: merge_as(&base.props, &theirs.props, &mine.props)?,
        grid: merge_as(&base.grid, &theirs.grid, &mine.grid)?,
        rows: each([&base.rows, &theirs.rows, &mine.rows], same_row, merge_rows)?,
        controls: merge_as(&base.controls, &theirs.controls, &mine.controls)?,
    })))
}

pub fn differing(old: &Blocks, new: &Blocks) -> Vec<Cut> {
    cuts(old, new, same_block)
}
