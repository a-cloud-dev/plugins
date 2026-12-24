use crate::cells::Cell;
use crate::desk::Desk;
use crate::flow::flowing;
use crate::letters::around;
use pdfcraft_engine::{TextBlock, TextLine};
use std::ops::Range;

const MOST: usize = 20_000;

fn paragraph(
    rows: &[Vec<Cell>],
    at: Range<usize>,
    held: &TextBlock,
    lines: &[TextLine],
) -> Option<Cell> {
    let own = rows.get(at.clone())?;
    let first = own.iter().flatten().next()?;
    let boxes: Vec<[f64; 4]> = own.iter().flatten().map(|cell| cell.rect).collect();
    let rect = around(&boxes)?;
    let texts: Vec<&str> = held.editor_text.split('\n').collect();
    let block = TextBlock {
        editor_text: texts.get(at.clone())?.join("\n"),
        reflow_text: String::new(),
        rows: held.rows.get(at)?.to_vec(),
        rect,
        ..held.clone()
    };
    Some(Cell {
        text: flowing(&block, lines),
        lines: block.editor_text,
        many: true,
        rect,
        ..first.clone()
    })
}

pub(crate) fn fields(
    rows: &[Vec<Cell>],
    table: &[bool],
    held: &TextBlock,
    lines: &[TextLine],
) -> Vec<Cell> {
    let mut out = Vec::new();
    let mut from = 0;
    for (at, is) in table.iter().chain([&true]).enumerate() {
        if *is {
            out.extend(paragraph(rows, from..at, held, lines));
            out.extend(rows.get(at).into_iter().flatten().cloned());
            from = at + 1;
        }
    }
    out
}

impl Desk {
    pub(crate) fn known_starts(&self, page: usize) -> Vec<(f64, f64)> {
        let known = self.starts.iter().find(|(own, _)| *own == page);
        known.map_or_else(Vec::new, |(_, starts)| starts.clone())
    }

    pub(crate) fn remember_starts(&mut self, page: usize) -> Result<(), String> {
        let document = self.document()?;
        let blocks = document.text_blocks(page);
        let lines = document.text_lines(page);
        let whole = |held: &TextBlock| {
            let first = lines.get(*held.lines.first()?)?;
            Some((held.rect[0], first.baseline()[1]))
        };
        let mut now = Vec::new();
        for (held, cells) in blocks.iter().zip(self.cells(page)?) {
            now.extend(whole(held));
            now.extend(cells.iter().map(|cell| (cell.rect[0], cell.level)));
        }
        let before = self.known_starts(page);
        let new = |(left, level): &(f64, f64)| {
            let same = |(x, y): &(f64, f64)| (x - left).abs() < 0.1 && (y - level).abs() < 0.1;
            !before.iter().any(same)
        };
        now.retain(new);
        now.extend(&before);
        now.truncate(MOST);
        self.starts.retain(|(own, _)| *own != page);
        self.starts.push((page, now));
        Ok(())
    }
}
