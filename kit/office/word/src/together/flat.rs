use std::mem::discriminant;
use std::sync::Arc;

use office_bridge::together::line::{cuts, newest, same_letter};
use office_bridge::together::tree::merge_as;
use office_bridge::together::weave::{Woven, merged, woven};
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

fn region(base: &[Arc<Block>], theirs: &[Arc<Block>], mine: &[Arc<Block>]) -> Merged<Blocks> {
    let texts = [base, theirs, mine].map(flat);
    if texts.iter().any(|text| text.len() > MOST_LETTERS) {
        return Err(Clash("a long stretch was changed twice".into()));
    }
    let mut out = Builder::default();
    let mut clash = None;
    woven(
        [&texts[0], &texts[1], &texts[2]],
        same_item,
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

fn each<T: Clone + PartialEq>(
    [base, theirs, mine]: [&[T]; 3],
    one: impl Fn(&T, &T, &T) -> Merged<T>,
) -> Merged<Vec<T>> {
    let mut clash = None;
    let out = merged([base, theirs, mine], T::eq, |base, theirs, mine| {
        if base.len() != theirs.len() || base.len() != mine.len() {
            if !base.is_empty() {
                clash = Some(Clash("a table was changed twice".into()));
            }
            return [theirs, mine].concat();
        }
        let steps = base.iter().zip(theirs).zip(mine);
        let all = steps
            .map(|((a, b), c)| one(a, b, c))
            .collect::<Merged<Vec<T>>>();
        all.unwrap_or_else(|found| {
            clash = Some(found);
            Vec::new()
        })
    });
    clash.map_or(Ok(out), Err)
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
        cells: each([&base.cells, &theirs.cells, &mine.cells], merge_cells)?,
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
        rows: each([&base.rows, &theirs.rows, &mine.rows], merge_rows)?,
        controls: merge_as(&base.controls, &theirs.controls, &mine.controls)?,
    })))
}

pub fn differing(old: &Blocks, new: &Blocks) -> Vec<office_bridge::together::line::Cut> {
    cuts(old, new, same_block)
}
