use crate::carrier::Changes;
use crate::desk::Desk;
use crate::fields::fields;
use crate::flow::BULLETS;
use crate::letters::{Word, words};
use crate::links::Place;
use crate::rules::{Rule, rules};
use crate::shows::shows;
use crate::spread::together;
use pdfcraft_content::Op;
use pdfcraft_engine::{BlockStyle, Edit, TextBlock, TextLine};
use std::ops::Range;

pub(crate) const STEP: usize = 1_000_000;
pub(crate) const APART: f64 = 0.4;
const WIDE: f64 = 0.9;
const EVEN: f64 = 0.8;
const NEAR: f64 = 6.0;
const OVER: f64 = 0.15;
const FREE: f64 = 3.0;
const TOUCHING: f64 = 0.12;
pub(crate) const AWAY: f64 = 7000.0;

#[derive(Clone)]
pub(crate) struct Cell {
    pub id: usize,
    pub text: String,
    pub rect: [f64; 4],
    pub run: usize,
    pub lines: String,
    pub many: bool,
    pub level: f64,
    pub size: f64,
}

pub(crate) fn is_marker(text: &str) -> bool {
    let number = text.trim_end_matches(['.', ')']);
    match text.strip_prefix(BULLETS) {
        Some(rest) => rest.is_empty(),
        None => {
            number.len() < text.len()
                && number.len() < 4
                && number.chars().all(char::is_alphanumeric)
        }
    }
}

fn parts(at: usize, held: &TextBlock, lines: &[TextLine], starts: &[(f64, f64)]) -> Vec<Vec<Cell>> {
    let mut number = 0;
    let mut rows = Vec::new();
    for row in &held.rows {
        let mut cells: Vec<Cell> = Vec::new();
        let mut last = (0, 0);
        let runs = row.iter().filter_map(|run| Some((*run, lines.get(*run)?)));
        for (run, line, word) in
            runs.flat_map(|(run, line)| words(line).into_iter().map(move |word| (run, line, word)))
        {
            if word.text.is_empty() {
                continue;
            }
            let near = |cell: &&mut Cell| {
                let gap = word.rect[0] - cell.rect[2];
                let known = || begins(starts, &word, line);
                let over = (run, word.piece) != last
                    && (gap < -line.size * OVER || (gap < line.size * TOUCHING && known()));
                !over && (gap < line.size * APART || is_marker(&cell.text))
            };
            let joined = cells.last_mut().filter(near);
            last = (run, word.piece);
            if let Some(cell) = joined {
                if word.rect[0] - cell.rect[2] > line.size * 0.12 {
                    cell.text.push(' ');
                }
                cell.text.push_str(&word.text);
                cell.rect = [
                    cell.rect[0],
                    cell.rect[1].min(word.rect[1]),
                    word.rect[2],
                    cell.rect[3].max(word.rect[3]),
                ];
                continue;
            }
            number += 1;
            cells.push(Cell {
                id: at + number * STEP,
                text: word.text.clone(),
                rect: word.rect,
                run,
                lines: String::new(),
                many: false,
                level: line.baseline()[1],
                size: line.size,
            });
        }
        rows.push(cells);
    }
    rows
}

fn begins(starts: &[(f64, f64)], word: &Word, line: &TextLine) -> bool {
    starts.iter().any(|(left, level)| {
        let far = (level - line.baseline()[1]).abs();
        (left - word.rect[0]).abs() < EVEN / 2.0 && far < line.size * NEAR
    })
}

fn divided(blocks: &[TextBlock], lines: &[TextLine], starts: &[(f64, f64)]) -> Vec<Vec<Vec<Cell>>> {
    let plain = |held: &TextBlock| held.rotation.abs() < 0.5 && !held.invisible;
    let all = blocks.iter().enumerate();
    all.map(|(at, held)| match plain(held) {
        true => parts(at, held, lines, starts),
        false => Vec::new(),
    })
    .collect()
}

fn starts(blocks: &[TextBlock], lines: &[TextLine]) -> Vec<(f64, f64)> {
    let all = divided(blocks, lines, &[]);
    let cells = all.iter().flatten().flatten();
    cells.map(|cell| (cell.rect[0], cell.level)).collect()
}

fn stands_between(rule: &Rule, left: &Cell, right: &Cell) -> bool {
    let middle = left.level + left.size * 0.3;
    rule.to - rule.from < left.size * 0.3
        && rule.from > left.rect[2] - 1.0
        && rule.to < right.rect[0] + 1.0
        && rule.low < middle
        && rule.high > middle
}

fn lines_up(left: &Cell, right: &Cell, others: &[&Cell], ends: bool) -> bool {
    let wide = right.rect[0] - left.rect[2] > left.size * WIDE;
    others.iter().any(|other| {
        let far = (other.level - left.level).abs();
        let same = |a: f64, b: f64| (a - b).abs() < EVEN;
        far > left.size * 0.5
            && far < left.size * NEAR
            && (same(other.rect[0], right.rect[0])
                || same(other.rect[2], left.rect[2])
                || (ends && same(other.rect[2], right.rect[2]))
                || (ends && wide && same(other.rect[0], left.rect[0])))
    })
}

fn table_rows(
    rows: &[Vec<Cell>],
    others: &[&Cell],
    bars: &[Rule],
    known: &[(f64, f64)],
) -> Vec<bool> {
    let alone = rows.len() == 1;
    let apart = |pair: &&[Cell]| {
        let [left, right] = pair else { return false };
        bars.iter().any(|bar| stands_between(bar, left, right))
            || known.iter().any(|(x, level)| {
                (x - right.rect[0]).abs() < 0.1 && (level - right.level).abs() < 0.1
            })
            || lines_up(left, right, others, alone)
    };
    let pairs = |row: &Vec<Cell>| row.windows(2).filter(apart).count();
    let found: Vec<usize> = rows.iter().map(pairs).collect();
    let all: usize = rows.iter().map(|row| row.len().saturating_sub(1)).sum();
    if all > 0 && found.iter().sum::<usize>() * 2 >= all.max(rows.len()) {
        return found.iter().map(|pairs| *pairs > 0).collect();
    }
    let end = |row: &Vec<Cell>| row.last().map_or(f64::MIN, |cell| cell.rect[2]);
    let right = rows.iter().map(end).fold(f64::MIN, f64::max);
    let short = |row: &Vec<Cell>| {
        row.first()
            .is_some_and(|cell| end(row) < right - cell.size * FREE)
    };
    let mut own: Vec<bool> = rows
        .iter()
        .zip(found)
        .map(|(row, pairs)| pairs > 0 && short(row))
        .collect();
    if !own.windows(2).any(|pair| pair == [true, true]) {
        own.fill(false);
    }
    own
}

fn cells(
    blocks: &[TextBlock],
    lines: &[TextLine],
    bars: &[Rule],
    known: &[(f64, f64)],
) -> Vec<Vec<Cell>> {
    let mut all = starts(blocks, lines);
    all.extend(known);
    let split = divided(blocks, lines, &all);
    let every: Vec<&Cell> = split.iter().flatten().flatten().collect();
    let table = |(rows, held): (&Vec<Vec<Cell>>, &TextBlock)| {
        let own = table_rows(rows, &every, bars, known);
        match own.contains(&true) {
            true => fields(rows, &own, held, lines),
            false => Vec::new(),
        }
    };
    split.iter().zip(blocks).map(table).collect()
}

impl Cell {
    fn holds(&self, [x, y]: [f64; 2]) -> bool {
        let tall = self.rect[3] - self.rect[1];
        let level = (y - self.level).abs() < tall * 0.5;
        let inside = self.many && (self.rect[1]..self.rect[3]).contains(&y);
        (self.rect[0] - 1.0..self.rect[2]).contains(&x) && (level || inside)
    }
}

fn shifted(ops: &[Op], block: &[Cell], id: usize) -> Changes {
    let mut out = Vec::new();
    let mut other = false;
    for shown in shows(ops) {
        if let Some(place) = shown.place {
            let holding = block.iter().filter(|cell| cell.holds(place));
            let cell = holding.max_by(|a, b| a.rect[0].total_cmp(&b.rect[0]));
            other = cell.is_some_and(|cell| cell.id != id);
        }
        if other {
            let (away, back) = (shown.rise + AWAY, shown.rise);
            let Range { start, end } = shown.bytes;
            out.push((start..start, format!("\n{away} Ts\n")));
            out.push((end..end, format!("\n{back} Ts\n")));
        }
    }
    out
}

fn restored(ops: &[Op]) -> Changes {
    let far = |op: &Op| op.is("Ts") && op.num(0).is_some_and(|rise| rise > AWAY / 2.0);
    let mut out = Vec::new();
    for three in ops.windows(3) {
        if let [away, _, back] = three
            && far(away)
            && back.is("Ts")
        {
            out.push((away.span.start..away.span.end, String::new()));
            out.push((back.span.start..back.span.end, String::new()));
        }
    }
    out
}

pub(crate) fn right_bound(cell: &Cell, all: &[Vec<Cell>]) -> bool {
    let others = || {
        all.iter().flatten().filter(|other| {
            let far = (other.level - cell.level).abs();
            far > cell.size * 0.5 && far < cell.size * NEAR
        })
    };
    let even = |a: [f64; 4], side: usize| {
        let edge = |rect: [f64; 4]| rect.get(side).copied().unwrap_or_default();
        (edge(a) - edge(cell.rect)).abs() < EVEN
    };
    let only = |side: usize, not: usize| {
        others().any(|other| even(other.rect, side) && !even(other.rect, not))
    };
    !cell.many && only(2, 0) && !only(0, 2)
}

impl Desk {
    pub(crate) fn cells(&self, page: usize) -> Result<Vec<Vec<Cell>>, String> {
        let document = self.document()?;
        let (blocks, lines) = (document.text_blocks(page), document.text_lines(page));
        let known = self.known_starts(page);
        let mut found = None;
        self.redrawing(page, |ops| {
            found = Some(cells(&blocks, &lines, &rules(ops), &known));
            Changes::new()
        })?;
        Ok(found.unwrap_or_else(|| vec![Vec::new(); blocks.len()]))
    }

    pub(crate) fn in_cell(&mut self, place: &Place, style: &BlockStyle) -> Result<(), String> {
        let (page, id, _) = place;
        let all = self.cells(*page)?;
        let gone = || "the text is no longer there".to_string();
        let block = all.get(id % STEP).ok_or_else(gone)?;
        let cell = block.iter().find(|cell| cell.id == *id).ok_or_else(gone)?;
        let right = style.align.is_none() && style.offset.is_none() && right_bound(cell, &all);
        self.alone(place, block, cell, style, right)
    }

    pub(crate) fn alone(
        &mut self,
        place: &Place,
        block: &[Cell],
        cell: &Cell,
        style: &BlockStyle,
        right: bool,
    ) -> Result<(), String> {
        let (page, id, _) = place;
        let gone = || "the text is no longer there".to_string();
        let away = self.redrawing(*page, |ops| shifted(ops, block, *id))?;
        let away = away.ok_or("this table cannot be changed")?;
        self.apply(away.clone())?;
        let done = self.rewritten(place, cell, style, right);
        let restore = done.and_then(|edit| {
            let back = self.redrawing(*page, restored)?;
            self.back()?;
            Ok((edit, back.ok_or_else(gone)?))
        });
        self.back()?;
        let (edit, restore) = restore?;
        self.apply(together(vec![away, edit, restore]))
    }

    fn rewritten(
        &mut self,
        place: &Place,
        cell: &Cell,
        style: &BlockStyle,
        right: bool,
    ) -> Result<Edit, String> {
        let (page, _, text) = place;
        let found = |desk: &Self| -> Result<(usize, f64), String> {
            let blocks = desk.document()?.text_blocks(*page);
            let near = |held: &TextBlock| {
                (held.rect[0] - cell.rect[0]).abs() + (held.rect[1] - cell.rect[1]).abs() < 1.0
            };
            let block = blocks.iter().enumerate().find(|(_, held)| near(held));
            let gone = "the text is no longer there";
            let (at, held) = block.ok_or(gone)?;
            Ok((at, held.rect[2]))
        };
        let (block, _) = found(self)?;
        let edit = |style: BlockStyle| Edit::EditTextBlock {
            page: *page,
            block,
            text: text.clone(),
            style,
        };
        self.written(edit(style.clone()))?;
        let shift = found(self).map_or(0.0, |(_, end)| cell.rect[2] - end);
        if right && shift.abs() > EVEN / 4.0 {
            self.back()?;
            self.written(edit(BlockStyle {
                offset: Some([shift, 0.0]),
                ..style.clone()
            }))?;
        }
        self.last
            .clone()
            .ok_or_else(|| "nothing was changed".to_string())
    }
}

pub(crate) fn is_cell(block: usize) -> bool {
    block >= STEP
}
