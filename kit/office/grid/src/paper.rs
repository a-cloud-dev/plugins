use std::borrow::Cow;

use gridcraft_engine::cmd::print::{PrintOptions, SheetLayout, layout_sheet};
use gridcraft_engine::core::{CellRef, RangeRef};
use gridcraft_engine::model::{PageOrder, Sheet, SheetViewMode, Workbook};
use serde_json::{Value as Json, json};

use crate::axis::Breaks;
use crate::editor::Editor;
use crate::print::{on_paper, texts};
use crate::window::{Place, axes, indexes};

const GAP: f64 = 24.0;
const POINT: f64 = 0.75;
const AHEAD: f32 = 3.0;

type Bands = Vec<(u32, u32)>;

#[derive(Clone)]
pub(crate) struct Paper {
    layout: SheetLayout,
    pages: usize,
    printed: (usize, usize),
    rows: Bands,
    cols: Bands,
    pub down: Breaks,
    pub across: Breaks,
}

impl PartialEq for Paper {
    fn eq(&self, other: &Self) -> bool {
        (&self.down, &self.across, &self.rows, &self.cols, self.pages)
            == (
                &other.down,
                &other.across,
                &other.rows,
                &other.cols,
                other.pages,
            )
    }
}

fn reached(bands: &Bands, last: u32) -> usize {
    bands.iter().filter(|(first, _)| *first <= last).count()
}

fn with_one_ahead(bands: &Bands, last: u32) -> Bands {
    bands
        .iter()
        .copied()
        .take(reached(bands, last) + 1)
        .collect()
}

fn wider(sheet: &Sheet, area: RangeRef, layout: &SheetLayout) -> RangeRef {
    let pixels = |points: f32| points / (0.75 * layout.scale) * AHEAD;
    let lines = |points: f32, size: f32| (pixels(points) / size.max(4.0)).ceil().min(9000.0) as u32;
    RangeRef {
        start: CellRef { row: 0, col: 0 },
        end: CellRef {
            row: area.end.row + lines(layout.page_h, sheet.default_row_height),
            col: area.end.col + lines(layout.page_w, sheet.default_col_width),
        },
    }
}

fn beyond(mut area: RangeRef, cell: CellRef) -> RangeRef {
    area.end.row = area.end.row.max(cell.row);
    area.end.col = area.end.col.max(cell.col);
    area
}

fn at_its_scale(mut wb: Workbook, at: usize, scale: f32) -> Workbook {
    if let Some(sheet) = wb.sheet_mut(at) {
        sheet.print.fit_to = None;
        sheet.print.scale = (scale * 100.0).floor().max(10.0) as u16;
        sheet.print.row_breaks.clear();
        sheet.print.col_breaks.clear();
    }
    wb
}

impl Paper {
    fn of(wb: &Workbook, at: usize, active: CellRef) -> Option<Self> {
        let options = PrintOptions::default();
        let printed = layout_sheet(wb, at, &options, None)?;
        let pages = printed.pages.len();
        let wb = if printed.manual_breaks {
            Cow::Borrowed(wb)
        } else {
            Cow::Owned(at_its_scale(wb.clone(), at, printed.scale))
        };
        let sheet = wb.sheet(at)?;
        let mut used = printed.area;
        if let Some(range) = sheet.used_range() {
            used = beyond(used, range.end);
        }
        let seen = beyond(used, active);
        let layout = layout_sheet(&wb, at, &options, Some(wider(sheet, seen, &printed)))?;
        let counts = (
            reached(&layout.row_bands, used.end.row),
            reached(&layout.col_bands, used.end.col),
        );
        let rows = with_one_ahead(&layout.row_bands, seen.end.row);
        let cols = with_one_ahead(&layout.col_bands, seen.end.col);
        Some(Self::placed(sheet, layout, (rows, cols), counts, pages))
    }

    fn placed(
        sheet: &Sheet,
        layout: SheetLayout,
        (rows, cols): (Bands, Bands),
        printed: (usize, usize),
        pages: usize,
    ) -> Self {
        let firsts = |bands: &Bands| bands.iter().map(|(first, _)| *first).collect::<Vec<_>>();
        let (row_index, col_index) = indexes(sheet);
        let dot = 1.0 / (POINT * f64::from(layout.scale));
        let [left, _, top, ..] = layout.margins.map(|margin| f64::from(margin) * dot);
        let (wide, high) = (
            f64::from(layout.page_w) * dot,
            f64::from(layout.page_h) * dot,
        );
        let down = Breaks::new(&row_index, &firsts(&rows), GAP + top, GAP + high);
        let across = Breaks::new(&col_index, &firsts(&cols), GAP + left, GAP + wide);
        Self {
            layout,
            pages: pages.max(1),
            printed,
            rows,
            cols,
            down,
            across,
        }
    }

    fn number(&self, row: usize, col: usize) -> Option<usize> {
        let (rows, cols) = self.printed;
        if row >= rows || col >= cols {
            return None;
        }
        Some(match self.layout.settings.page_order {
            PageOrder::DownThenOver => col * rows + row + 1,
            PageOrder::OverThenDown => row * cols + col + 1,
        })
    }
}

impl Editor {
    pub(crate) fn on_pages(&self) -> Option<Paper> {
        let document = self.document().ok()?;
        self.sheet()
            .filter(|sheet| sheet.view == SheetViewMode::PageLayout)?;
        let wb = on_paper(&document.wb, self.language);
        Paper::of(&wb, document.sheet_index(), document.selection.active)
    }

    pub(crate) fn leaves(&self) -> Option<Json> {
        let (paper, sheet, document) = (self.paper.as_ref()?, self.sheet()?, self.document().ok()?);
        let (rows, cols) = axes(sheet, Some(paper));
        let layout = &paper.layout;
        let dot = 1.0 / (POINT * f64::from(layout.scale));
        let [left, _, top, ..] = layout.margins.map(|margin| f64::from(margin) * dot);
        let (wide, high) = (
            f64::from(layout.page_w) * dot,
            f64::from(layout.page_h) * dot,
        );
        let mut found = Vec::new();
        for (row, (first_row, last_row)) in paper.rows.iter().enumerate() {
            for (col, (first_col, last_col)) in paper.cols.iter().enumerate() {
                let (x, y) = (cols.start(*first_col), rows.start(*first_row));
                let frame = [x - left, y - top, wide, high];
                if !near(frame, self.place) {
                    continue;
                }
                let number = paper.number(row, col);
                let context = self.context(
                    &document.wb,
                    layout,
                    &document.title,
                    (number.unwrap_or(1), paper.pages),
                );
                let (header, footer) = texts(&layout.settings, &context);
                found.push(json!({
                    "frame": frame,
                    "body": [x, y, cols.length(*first_col, *last_col), rows.length(*first_row, *last_row)],
                    "number": number,
                    "header": header,
                    "footer": footer,
                }));
            }
        }
        let count = |bands: &Bands| f64::from(u32::try_from(bands.len()).unwrap_or(u32::MAX));
        Some(json!({
            "leaves": found,
            "dot": dot,
            "width": layout.page_w,
            "margins": layout.margins,
            "end": [count(&paper.rows) * (GAP + high) + GAP, count(&paper.cols) * (GAP + wide) + GAP],
        }))
    }
}

fn near([x, y, width, height]: [f64; 4], place: Place) -> bool {
    x < place.x + place.width
        && x + width > place.x
        && y < place.y + place.height
        && y + height > place.y
}
