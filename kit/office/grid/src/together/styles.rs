use std::collections::BTreeMap;
use std::sync::Arc;

use gridcraft_engine::model::{LineInfo, Sheet, StyleId, StyleTable, Workbook};

fn alike(own: &StyleTable, other: &StyleTable) -> usize {
    let pairs = own.iter().zip(other.iter());
    pairs.take_while(|((_, a), (_, b))| a == b).count()
}

pub fn onto(book: &Arc<Workbook>, table: &StyleTable) -> Arc<Workbook> {
    let same = alike(&book.styles, table);
    if same == table.len() || same == book.styles.len() {
        let mut out = book.clone();
        if book.styles.len() < table.len() {
            Arc::make_mut(&mut out).styles = table.clone();
        }
        return out;
    }
    let mut styles = table.clone();
    let moved: BTreeMap<StyleId, StyleId> = book
        .styles
        .iter()
        .skip(same)
        .map(|(id, style)| (id, styles.intern(style.clone())))
        .collect();
    let mut out = book.clone();
    let target = Arc::make_mut(&mut out);
    target.styles = styles;
    for sheet in &mut target.sheets {
        repaint(sheet, &moved);
    }
    out
}

fn repaint(sheet: &mut Arc<Sheet>, moved: &BTreeMap<StyleId, StyleId>) {
    let other = |id: StyleId| moved.get(&id).copied().filter(|new| *new != id);
    let cells: Vec<_> = sheet
        .cells
        .iter()
        .filter_map(|(at, cell)| Some((at, other(cell.style)?)))
        .collect();
    let line = |line: &LineInfo| line.style.and_then(other).is_some();
    let lines = sheet.rows.values().chain(sheet.cols.values()).any(line);
    if cells.is_empty() && !lines {
        return;
    }
    let sheet = Arc::make_mut(sheet);
    for (at, style) in cells {
        if let Some(cell) = sheet.cells.get_mut(at) {
            cell.style = style;
        }
    }
    for line in sheet.rows.values_mut().chain(sheet.cols.values_mut()) {
        line.style = line.style.map(|id| other(id).unwrap_or(id));
    }
}
