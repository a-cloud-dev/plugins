use crate::carrier::Changes;
use crate::cells::{AWAY, Cell, is_cell, right_bound};
use crate::desk::Desk;
use crate::flow::letters;
use crate::rules::{Rule, rules};
use pdfcraft_engine::{Edit, TextBlock, TextLine};

const CLOSE: f64 = 0.25;
const FAR: f64 = 14_000.0;
const TALL: f64 = 0.3;

type Lone = (Cell, Vec<[f64; 4]>, bool);

pub(crate) struct Room {
    text: Vec<char>,
    pub page: usize,
    pub start: f64,
    pub left: f64,
    pub end: f64,
    pub top: f64,
    pub right: f64,
    pub floor: f64,
    pub wraps: bool,
    pub size: f64,
}

fn is_beside(cell: &Cell, low: f64, high: f64) -> bool {
    let middle = cell.level + cell.size * TALL;
    low < middle && high > middle
}

fn right_of(cell: &Cell, others: &[[f64; 4]], bars: &[Rule]) -> f64 {
    let after = |x: &f64| *x > cell.rect[0] + cell.size;
    let texts = others
        .iter()
        .filter(|rect| is_beside(cell, rect[1], rect[3]));
    let texts = texts.map(|rect| rect[0]).filter(after);
    let standing = |bar: &&Rule| bar.to - bar.from < cell.size * TALL;
    let bars = bars.iter().filter(standing);
    let bars = bars.filter(|bar| is_beside(cell, bar.low, bar.high));
    let nearest = texts.chain(bars.map(|bar| bar.from).filter(after));
    nearest.fold(f64::MAX, f64::min) - cell.size * CLOSE
}

fn left_of(cell: &Cell, others: &[[f64; 4]]) -> f64 {
    let texts = others
        .iter()
        .filter(|rect| is_beside(cell, rect[1], rect[3]));
    let before = texts.map(|rect| rect[2]).filter(|x| *x < cell.rect[2]);
    before.fold(f64::MIN, f64::max) + cell.size * CLOSE
}

fn floor_of(cell: &Cell, right: f64, others: &[[f64; 4]], bars: &[Rule]) -> f64 {
    let over = |from: f64, to: f64| from < right && to > cell.rect[0];
    let texts = others.iter().filter(|rect| over(rect[0], rect[2]));
    let texts = texts.map(|rect| rect[3]);
    let lying = bars
        .iter()
        .filter(|bar| bar.high - bar.low < cell.size * TALL);
    let lying = lying
        .filter(|bar| over(bar.from, bar.to))
        .map(|bar| bar.high);
    let below = |top: &f64| *top < cell.level + cell.size * TALL;
    texts.chain(lying).filter(below).fold(0.0, f64::max)
}

fn settled(rect: &mut [f64; 4]) {
    if rect[1] > AWAY / 2.0 {
        rect[1] -= AWAY;
        rect[3] -= AWAY;
    }
}

impl Desk {
    fn single(&self, page: usize, block: usize) -> Result<Option<Lone>, String> {
        let document = self.document()?;
        let blocks = document.text_blocks(page);
        let cells = self.cells(page)?;
        let own = blocks.iter().zip(&cells).enumerate();
        let whole = own.filter(|(at, (_, cells))| *at != block && cells.is_empty());
        let mut others: Vec<[f64; 4]> = whole.map(|(_, (held, _))| held.rect).collect();
        let every = cells.iter().flatten();
        others.extend(every.filter(|cell| cell.id != block).map(|cell| cell.rect));
        others.iter_mut().for_each(settled);
        if is_cell(block) {
            let mut every = cells.iter().flatten();
            let cell = every.find(|cell| cell.id == block && !cell.many);
            return Ok(cell.map(|cell| (cell.clone(), others, !right_bound(cell, &cells))));
        }
        let Some(held) = blocks.get(block).filter(|held| is_single(held)) else {
            return Ok(None);
        };
        let lines = document.text_lines(page);
        let line = held.lines.first().and_then(|line| lines.get(*line));
        Ok(line.map(|line| (whole_cell(block, held, line), others, true)))
    }

    pub(crate) fn room(&self, edit: &Edit) -> Result<Option<Room>, String> {
        let Edit::EditTextBlock {
            page,
            block,
            text,
            style,
        } = edit
        else {
            return Ok(None);
        };
        if !has_words(text)
            || style.width.is_some()
            || style.offset.is_some()
            || style.align.is_some()
        {
            return Ok(None);
        }
        let Some((cell, others, is_free)) = self.single(*page, *block)? else {
            return Ok(None);
        };
        let mut bars = Vec::new();
        self.redrawing(*page, |ops| {
            bars = rules(ops);
            Changes::new()
        })?;
        let right = right_of(&cell, &others, &bars).min(cell.rect[0] + FAR);
        let is_near = right < cell.rect[0] + FAR;
        let is_known = cell.rect[2] <= right;
        Ok(is_known.then(|| Room {
            text: letters([text.as_str()].into_iter()),
            page: *page,
            start: left_of(&cell, &others),
            size: cell.size,
            left: cell.rect[0],
            end: cell.rect[2],
            top: cell.rect[3],
            wraps: is_near && is_free && has_words(text),
            floor: floor_of(&cell, right, &others, &bars),
            right,
        }))
    }

    fn filled(&self, room: &Room) -> Result<Option<([f64; 4], bool)>, String> {
        let near = |rect: [f64; 4]| {
            let same = |a: f64, b: f64| (a - b).abs() < 1.0;
            let is_bound = same(rect[2], room.end) && rect[0] > room.start;
            same(rect[3], room.top) && (same(rect[0], room.left) || is_bound)
        };
        let is_whole = |text: &str| letters([text].into_iter()) == room.text;
        let blocks = self.document()?.text_blocks(room.page);
        let cells = self.cells(room.page)?;
        for (held, cells) in blocks.iter().zip(&cells) {
            if let Some(cell) = cells.iter().find(|cell| near(cell.rect)) {
                return Ok(Some((cell.rect, is_whole(&cell.text))));
            }
            if cells.is_empty() && near(held.rect) {
                return Ok(Some((held.rect, is_whole(&held.editor_text))));
            }
        }
        Ok(None)
    }

    pub(crate) fn is_in(&self, room: &Room, floor: f64) -> Result<bool, String> {
        let now = self.filled(room)?;
        Ok(now
            .is_some_and(|(rect, is_whole)| is_whole && rect[1] >= floor && rect[2] <= room.right))
    }

    pub(crate) fn too_wide(&self, room: &Room) -> Result<Option<(f64, bool)>, String> {
        let now = self.filled(room)?;
        let now = now.filter(|(rect, _)| rect[2] > room.right);
        Ok(now.map(|(rect, is_whole)| (rect[2] - rect[0], is_whole)))
    }

    pub(crate) fn wrapping(
        &mut self,
        edit: Edit,
        room: Option<Room>,
        set: impl Fn(&mut Self, Edit) -> Result<(), String>,
    ) -> Result<(), String> {
        set(self, edit.clone())?;
        let Some(room) = room else { return Ok(()) };
        let now = self.filled(&room)?;
        let is_over = |(rect, _): ([f64; 4], bool)| room.wraps && rect[2] > room.right;
        if now.is_some_and(|now| !is_over(now)) {
            return Ok(());
        }
        self.back()?;
        for right in [Some(room.right), now.is_none().then_some(FAR)] {
            let Some(right) = right else { break };
            if set(self, narrowed(&edit, right - room.left)).is_err() {
                continue;
            }
            let holds = |(rect, is_whole): ([f64; 4], bool)| {
                is_whole && rect[1] >= room.floor && rect[2] <= right
            };
            if self.filled(&room)?.is_some_and(holds) {
                return Ok(());
            }
            self.back()?;
        }
        set(self, edit)
    }
}

fn has_words(text: &str) -> bool {
    text.contains(' ') && text.contains(char::is_alphabetic)
}

fn is_single(held: &TextBlock) -> bool {
    held.rows.len() == 1 && held.rotation.abs() < 0.5 && !held.invisible
}

fn whole_cell(id: usize, held: &TextBlock, line: &TextLine) -> Cell {
    Cell {
        id,
        text: String::new(),
        rect: held.rect,
        run: 0,
        lines: String::new(),
        many: false,
        level: line.baseline()[1],
        size: line.size,
    }
}

fn narrowed(edit: &Edit, width: f64) -> Edit {
    let mut edit = edit.clone();
    if let Edit::EditTextBlock { style, .. } = &mut edit {
        style.width = Some(width);
    }
    edit
}
