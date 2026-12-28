use std::collections::HashSet;

use gridcraft_engine::cf::CfCache;
use gridcraft_engine::core::{CellRef, RangeRef, Value};
use gridcraft_engine::display::formula_hidden;
use gridcraft_engine::model::{LineIndex, Sheet, Style, Workbook};
use gridcraft_engine::numfmt::format_general_fit;
use serde_json::{Value as Json, json};

use crate::axis::Axis;
use crate::language::{Language, Shown};
use crate::lists::outline;
use crate::look::{Look, Styles, described, hex, look};
use crate::objects;
use crate::paper::Paper;
use crate::sparks::{Looks, sparkline};

const MAX_ROWS: u32 = 1_048_576;
const MAX_COLS: u32 = 16_384;
const MOST_LINES: usize = 700;

const NUMERIC: u32 = 1;
const COMMENT: u32 = 2;
const FILTER: u32 = 4;
const FILTERED: u32 = 8;
const LINK: u32 = 16;
const BOX: u32 = 32;
const TICKED: u32 = 64;
const FITTED: u32 = 128;
const ERROR: u32 = 256;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Default for Place {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: 1600.0,
            height: 1000.0,
        }
    }
}

pub(crate) struct Lines {
    axis: Axis,
    pub shown: Vec<u32>,
}

impl Lines {
    fn new(axis: Axis, frozen: u32, from: f64, length: f64) -> Self {
        let still = if frozen > 0 { axis.start(frozen) } else { 0.0 };
        let first = axis.at(still + from).max(frozen);
        let last = axis.at(still + from + length);
        let mut shown = Vec::new();
        if frozen > 0 {
            shown.extend(axis.visible(0, frozen - 1).take(MOST_LINES));
        }
        shown.extend(axis.visible(first, last).take(MOST_LINES));
        Self { axis, shown }
    }

    pub fn start(&self, line: u32) -> f64 {
        self.axis.start(line)
    }

    fn between(axis: Axis, [from, to, first, last]: [u32; 4]) -> Self {
        let mut shown = Vec::new();
        if to > from {
            shown.extend(axis.visible(from, to - 1).take(MOST_LINES));
        }
        shown.extend(axis.visible(first, last).take(MOST_LINES));
        Self { axis, shown }
    }

    fn list(&self) -> Vec<Json> {
        self.shown
            .iter()
            .map(|line| json!([line, self.start(*line), self.axis.size(*line)]))
            .collect()
    }
}

pub(crate) struct Painter<'a> {
    pub wb: &'a Workbook,
    pub at: usize,
    pub sheet: &'a Sheet,
    pub language: Language,
    pub cf: &'a mut CfCache,
    pub looks: &'a Looks,
    styles: Styles,
}

pub(crate) fn window(
    wb: &Workbook,
    at: usize,
    language: Language,
    cf: &mut CfCache,
    place: Place,
    paper: Option<&Paper>,
    looks: &Looks,
) -> Json {
    let Some(sheet) = wb.sheet(at) else {
        return Json::Null;
    };
    let frozen = sheet.freeze.filter(|_| paper.is_none()).unwrap_or_default();
    let (rows, cols) = axes(sheet, paper);
    let rows = Lines::new(rows, frozen.0, place.y, place.height);
    let cols = Lines::new(cols, frozen.1, place.x, place.width);
    let mut drawn = drawn((wb, at, sheet), language, cf, (&rows, &cols), looks);
    drawn["place"] = json!([place.x, place.y, place.width, place.height]);
    drawn["frozen"] = json!([still(&rows, frozen.0), still(&cols, frozen.1)]);
    drawn["outline"] = outline(sheet);
    drawn
}

pub(crate) fn sheet_part(
    wb: &Workbook,
    at: usize,
    language: Language,
    cf: &mut CfCache,
    (rows, cols): ([u32; 4], [u32; 4]),
    looks: &Looks,
) -> Json {
    let Some(sheet) = wb.sheet(at) else {
        return Json::Null;
    };
    let axes = axes(sheet, None);
    let (rows, cols) = (Lines::between(axes.0, rows), Lines::between(axes.1, cols));
    drawn((wb, at, sheet), language, cf, (&rows, &cols), looks)
}

pub(crate) fn indexes(sheet: &Sheet) -> (LineIndex, LineIndex) {
    (
        LineIndex::new(&sheet.rows, sheet.default_row_height, MAX_ROWS),
        LineIndex::new(&sheet.cols, sheet.default_col_width, MAX_COLS),
    )
}

pub(crate) fn axes(sheet: &Sheet, paper: Option<&Paper>) -> (Axis, Axis) {
    let (rows, cols) = indexes(sheet);
    let (down, across) = paper
        .map(|paper| (paper.down.clone(), paper.across.clone()))
        .unwrap_or_default();
    (Axis::new(rows, down), Axis::new(cols, across))
}

fn still(lines: &Lines, frozen: u32) -> f64 {
    if frozen > 0 { lines.start(frozen) } else { 0.0 }
}

fn drawn(
    (wb, at, sheet): (&Workbook, usize, &Sheet),
    language: Language,
    cf: &mut CfCache,
    (rows, cols): (&Lines, &Lines),
    looks: &Looks,
) -> Json {
    let mut painter = Painter {
        wb,
        at,
        sheet,
        language,
        cf,
        looks,
        styles: Styles::default(),
    };
    let merges = merges(sheet, rows, cols);
    let cells = painter.cells(rows, cols, &merges);
    let used = sheet.used_range();
    let end = used.map_or((0, 0), |range| (range.end.row + 1, range.end.col + 1));
    let objects = objects::list(&painter, rows, cols);
    json!({
        "sheet": at,
        "rows": rows.list(),
        "cols": cols.list(),
        "end": [rows.start(end.0), cols.start(end.1)],
        "cells": cells,
        "styles": painter.styles.list(),
        "merges": merges.iter().map(|range| placed(*range, rows, cols)).collect::<Vec<_>>(),
        "objects": objects,
        "gridlines": sheet.show_gridlines,
        "headings": sheet.show_headings,
    })
}

pub(crate) fn frame(sheet: &Sheet, paper: Option<&Paper>, cell: CellRef) -> [f64; 4] {
    let range = sheet.merge_at(cell).unwrap_or(RangeRef {
        start: cell,
        end: cell,
    });
    let (rows, cols) = axes(sheet, paper);
    [
        cols.start(range.start.col),
        rows.start(range.start.row),
        cols.length(range.start.col, range.end.col),
        rows.length(range.start.row, range.end.row),
    ]
}

fn placed(range: RangeRef, rows: &Lines, cols: &Lines) -> Json {
    let (x, y) = (cols.start(range.start.col), rows.start(range.start.row));
    let width = cols.axis.length(range.start.col, range.end.col);
    let height = rows.axis.length(range.start.row, range.end.row);
    let (start, end) = (range.start, range.end);
    json!([start.row, start.col, end.row, end.col, x, y, width, height])
}

fn merges(sheet: &Sheet, rows: &Lines, cols: &Lines) -> Vec<RangeRef> {
    let bounds = |lines: &[u32]| Some((*lines.first()?, *lines.last()?));
    let (Some(rows), Some(cols)) = (bounds(&rows.shown), bounds(&cols.shown)) else {
        return Vec::new();
    };
    sheet
        .merges
        .iter()
        .filter(|range| range.end.row >= rows.0 && range.start.row <= rows.1)
        .filter(|range| range.end.col >= cols.0 && range.start.col <= cols.1)
        .copied()
        .collect()
}

impl Painter<'_> {
    fn cells(&mut self, rows: &Lines, cols: &Lines, merges: &[RangeRef]) -> Vec<Json> {
        let shown: HashSet<u32> = rows.shown.iter().copied().collect();
        let across: HashSet<u32> = cols.shown.iter().copied().collect();
        let outside = merges
            .iter()
            .map(|range| range.start)
            .filter(|cell| !shown.contains(&cell.row) || !across.contains(&cell.col));
        let inside = rows.shown.iter().flat_map(|row| {
            cols.shown.iter().map(|col| CellRef {
                row: *row,
                col: *col,
            })
        });
        let plain = described(&Style::default(), None, &self.wb.theme);
        self.styles.add(plain);
        inside
            .chain(outside)
            .filter_map(|cell| self.cell(cell, cols))
            .collect()
    }

    fn cell(&mut self, cell: CellRef, cols: &Lines) -> Option<Json> {
        let look = look(self.wb, self.at, self.sheet, cell, self.cf);
        let value = self.sheet.value(cell);
        let width = cols.axis.size(cell.col);
        let (shown, mut flags) = self.text(cell, &value, &look, width as f32);
        flags |= self.marks(cell, &value, &look);
        let style = self.styles.of(&look, shown.colour, &self.wb.theme);
        let extra = self.extra(cell, &look, &shown, width as f32);
        if shown.text.is_empty() && style == 0 && flags == 0 && extra.is_null() {
            return None;
        }
        Some(json!([cell.row, cell.col, shown.text, style, flags, extra]))
    }

    fn text(&self, cell: CellRef, value: &Value, look: &Look, width: f32) -> (Shown, u32) {
        let plain = |text: String| Shown {
            text,
            colour: None,
            numeric: false,
            fill: None,
        };
        let code = look.style.num_fmt.as_str();
        let hidden = look.rule.as_ref().is_some_and(|rule| rule.hide_value);
        let zero = !self.sheet.show_zeros && value.as_f64() == Some(0.0);
        if hidden || zero || code == "checkbox" && matches!(value, Value::Bool(_) | Value::Empty) {
            return (plain(String::new()), 0);
        }
        let formula = self.sheet.cell(cell).and_then(|held| held.formula.as_ref());
        if let Some(formula) = formula
            .filter(|_| self.sheet.show_formulas && !formula_hidden(self.wb, self.sheet, cell))
        {
            let text = self.language.formula_out(&format!("={}", formula.text));
            return (plain(text), 0);
        }
        if let (Value::Number(number), "General") = (value, code) {
            let letter = look.style.font.size * 0.66;
            let room = ((width - 4.0) / letter).floor().clamp(1.0, 11.0) as usize;
            let text = format_general_fit(*number, room).unwrap_or_else(|| "#".repeat(room));
            return (plain(self.language.general(text)), NUMERIC | FITTED);
        }
        let shown = self.language.shown(value, code, self.wb);
        let flags = if shown.numeric { NUMERIC } else { 0 };
        (shown, flags)
    }

    fn marks(&self, cell: CellRef, value: &Value, look: &Look) -> u32 {
        let sheet = self.sheet;
        let checkbox = look.style.num_fmt.as_str() == "checkbox";
        let filter = sheet.has_filter_button(cell);
        [
            (sheet.comments.contains_key(&cell), COMMENT),
            (filter, FILTER),
            (filter && filtered(sheet, cell), FILTERED),
            (sheet.hyperlinks.contains_key(&cell), LINK),
            (
                checkbox && matches!(value, Value::Bool(_) | Value::Empty),
                BOX,
            ),
            (checkbox && matches!(value, Value::Bool(true)), TICKED),
            (matches!(value, Value::Error(_)), ERROR),
        ]
        .into_iter()
        .filter_map(|(holds, flag)| holds.then_some(flag))
        .sum()
    }

    fn extra(&self, cell: CellRef, look: &Look, shown: &Shown, width: f32) -> Json {
        let mut extra = serde_json::Map::new();
        if let Some(rule) = &look.rule {
            if let Some((part, colour, gradient)) = rule.bar {
                extra.insert("bar".into(), json!([part, hex(colour), gradient]));
            }
            if let Some((set, at)) = &rule.icon {
                extra.insert("icon".into(), json!([set, at]));
            }
        }
        if let Some((filler, at)) = shown.fill {
            let at = shown.text.get(..at).map_or(0, |text| text.chars().count());
            extra.insert("repeat".into(), json!([filler, at]));
        }
        if let Some(line) = sparkline(self, cell, width) {
            extra.insert("spark".into(), line);
        }
        if extra.is_empty() {
            Json::Null
        } else {
            Json::Object(extra)
        }
    }
}

fn filtered(sheet: &Sheet, cell: CellRef) -> bool {
    let table = sheet
        .table_at(cell)
        .is_some_and(|table| has(&table.filter, cell.col - table.range.start.col));
    table
        || sheet.autofilter.as_ref().is_some_and(|filter| {
            filter.range.contains(cell) && has(&filter.criteria, cell.col - filter.range.start.col)
        })
}

fn has<T>(criteria: &[(u32, T)], column: u32) -> bool {
    criteria.iter().any(|(at, _)| *at == column)
}
