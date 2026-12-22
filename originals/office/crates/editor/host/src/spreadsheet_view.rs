use crate::EditorError;
use crate::spreadsheet::SpreadsheetEditor;
use gridcraft_engine::DocState;
use gridcraft_engine::core::{CellRef, RangeRef, Value as Cell};
use gridcraft_engine::display::{cell_text, edit_text, stats};
use gridcraft_engine::model::style::{Color, HAlign, Underline};
use gridcraft_engine::model::{Sheet, Visibility, Workbook};
use serde_json::{Value, json};

const MAX_ROWS: u32 = 400;
const MAX_COLS: u32 = 100;
const LAST_ROW: u32 = 1_048_575;
const LAST_COL: u32 = 16_383;

fn number(query: &Value, key: &str, default: u32) -> u32 {
    query
        .get(key)
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .unwrap_or(default)
}

fn hex(color: &Color, workbook: &Workbook) -> Option<String> {
    color.hex(&workbook.theme)
}

fn align(h: &HAlign, value: &Cell) -> &'static str {
    match h {
        HAlign::Left | HAlign::Fill | HAlign::Justify | HAlign::Distributed => "left",
        HAlign::Center | HAlign::CenterAcross => "center",
        HAlign::Right => "right",
        HAlign::General => match value {
            Cell::Number(_) => "right",
            Cell::Bool(_) | Cell::Error(_) => "center",
            _ => "left",
        },
    }
}

fn cell_json(workbook: &Workbook, sheet: &Sheet, at: CellRef) -> Option<Value> {
    let source = sheet.cell(at)?;
    let value = sheet.value(at);
    let style = workbook.styles.get(sheet.style_id(at));
    let text = cell_text(workbook, sheet, at);
    if text.is_empty() && style.fill.pattern == Default::default() {
        return None;
    }
    let mut cell = json!({
        "r": at.row, "c": at.col, "t": text,
        "a": align(&style.align.h, &value),
    });
    let fields = cell.as_object_mut()?;
    if style.font.bold {
        fields.insert("b".into(), json!(true));
    }
    if style.font.italic {
        fields.insert("i".into(), json!(true));
    }
    if style.font.underline != Underline::None {
        fields.insert("u".into(), json!(true));
    }
    if style.align.wrap {
        fields.insert("w".into(), json!(true));
    }
    if let Some(color) = hex(&style.font.color, workbook) {
        fields.insert("fg".into(), json!(color));
    }
    if let Some(color) =
        hex(&style.fill.fg, workbook).filter(|_| style.fill.pattern != Default::default())
    {
        fields.insert("bg".into(), json!(color));
    }
    if source.formula.is_some() {
        fields.insert("f".into(), json!(true));
    }
    Some(cell)
}

fn shown(sheet: &Sheet, first: u32, count: u32, frozen: u32, rows: bool) -> Vec<u32> {
    let limit = if rows { MAX_ROWS } else { MAX_COLS };
    let hidden = |i: u32| {
        if rows {
            sheet.is_row_hidden(i)
        } else {
            sheet.is_col_hidden(i)
        }
    };
    let last = if rows { LAST_ROW } else { LAST_COL };
    let start = first.max(frozen).min(last);
    let take = usize::try_from(count.clamp(1, limit)).unwrap_or(1);
    (0..frozen.min(limit))
        .chain((start..=last).take(take))
        .filter(|i| !hidden(*i))
        .collect()
}

fn visible(sheet: &Sheet) -> bool {
    sheet.visibility == Visibility::Visible
}

fn sheets_json(workbook: &Workbook) -> Vec<Value> {
    workbook
        .sheets
        .iter()
        .map(|s| {
            json!({
                "name": s.name, "visible": visible(s),
                "tabColor": s.tab_color.as_ref().and_then(|c| hex(c, workbook)),
            })
        })
        .collect()
}

fn pages_json(workbook: &Workbook) -> Vec<Value> {
    workbook
        .sheets
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let extent = s
                .used_range()
                .map_or((0, 0), |u| (u.end.col + 1, u.end.row + 1));
            json!({"w": extent.0, "h": extent.1, "number": i + 1})
        })
        .collect()
}

fn shown_lines(sheet: &Sheet, query: &Value) -> (Vec<u32>, Vec<u32>) {
    let (freeze_rows, freeze_cols) = sheet.freeze.unwrap_or((0, 0));
    let rows = shown(
        sheet,
        number(query, "row", 0),
        number(query, "rows", 60),
        freeze_rows,
        true,
    );
    let cols = shown(
        sheet,
        number(query, "col", 0),
        number(query, "cols", 26),
        freeze_cols,
        false,
    );
    (rows, cols)
}

fn extent_json(used: RangeRef) -> Value {
    json!({"rows": used.end.row + 1, "cols": used.end.col + 1})
}

fn stats_json(sheet: &Sheet, doc: &DocState) -> Value {
    let found = stats(sheet, &doc.selection.ranges);
    json!({"count": found.count, "numeric": found.numeric, "sum": found.sum, "average": found.average})
}

fn selection_json(doc: &DocState, index: usize) -> Vec<Value> {
    doc.selection
        .ranges
        .iter()
        .map(|r| {
            json!({"page": index, "x": r.start.col, "y": r.start.row, "w": r.width(), "h": r.height()})
        })
        .collect()
}

impl SpreadsheetEditor {
    pub(crate) fn window(&mut self, query: &Value) -> Result<Value, EditorError> {
        let doc = self
            .session
            .active()
            .ok_or_else(|| EditorError::Query("no workbook".into()))?;
        let workbook = &doc.wb;
        let index = query
            .get("sheet")
            .and_then(Value::as_u64)
            .and_then(|v| usize::try_from(v).ok())
            .unwrap_or_else(|| workbook.active_sheet());
        let sheet = workbook
            .sheets
            .get(index)
            .ok_or_else(|| EditorError::Query(format!("no sheet {index}")))?;
        let (rows, cols) = shown_lines(sheet, query);
        let cells: Vec<Value> = rows
            .iter()
            .flat_map(|r| cols.iter().map(move |c| CellRef { row: *r, col: *c }))
            .filter_map(|at| cell_json(workbook, sheet, at))
            .collect();
        let active = doc.selection.active;
        let used = sheet.used_range();
        Ok(json!({
            "revision": self.revision,
            "sheet": index,
            "sheets": sheets_json(workbook),
            "pages": pages_json(workbook),
            "caret": {"page": index, "x": active.col, "top": active.row, "height": 1, "width": 1},
            "selection": selection_json(doc, index),
            "active": active.a1(),
            "ranges": doc.selection.ranges.iter().map(RangeRef::a1).collect::<Vec<_>>(),
            "layoutMs": 0,
            "formula": edit_text(workbook, sheet, active),
            "freeze": sheet.freeze.map(|(r, c)| json!({"rows": r, "cols": c})),
            "used": used.map(extent_json),
            "defaults": {"colWidth": sheet.default_col_width, "rowHeight": sheet.default_row_height},
            "rowIndex": rows,
            "colIndex": cols,
            "colWidths": cols.iter().map(|c| sheet.col_width(*c)).collect::<Vec<_>>(),
            "rowHeights": rows.iter().map(|r| sheet.row_height(*r)).collect::<Vec<_>>(),
            "merges": sheet.merges.iter().map(RangeRef::a1).collect::<Vec<_>>(),
            "window": {"row": number(query, "row", 0), "col": number(query, "col", 0), "rows": rows.len(), "cols": cols.len()},
            "gridlines": sheet.show_gridlines,
            "stats": stats_json(sheet, doc),
            "names": workbook.names.iter().filter(|n| !n.hidden).map(|n| json!({"name": n.name, "refers": n.formula})).collect::<Vec<_>>(),
            "sheetName": sheet.name,
            "cells": cells,
        }))
    }
}
