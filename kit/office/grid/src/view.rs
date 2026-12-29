use gridcraft_engine::core::{CellRef, RangeRef};
use gridcraft_engine::display::{edit_text, formula_hidden, stats};
use gridcraft_engine::model::{Sheet, Visibility};
use serde_json::{Value as Json, json};

use crate::editor::Editor;
use crate::look::{described, look};
use crate::pivoted;
use crate::sparks;
use crate::window::{frame, window};

const LAST_ROW: u32 = 1_048_575;
const LAST_COL: u32 = 16_383;

fn corners(range: &RangeRef) -> [u32; 4] {
    [
        range.start.row,
        range.start.col,
        range.end.row,
        range.end.col,
    ]
}

impl Editor {
    pub fn view(&mut self) -> Json {
        let paper = self.on_pages();
        let changed = self.now() != self.sent || paper != self.paper;
        let window = if changed {
            self.paper = paper;
            self.drawn()
        } else {
            Json::Null
        };
        let Ok(document) = self.document() else {
            return Json::Null;
        };
        let wb = &document.wb;
        let sheets: Vec<Json> = wb
            .sheets
            .iter()
            .map(|sheet| {
                json!({
                    "name": sheet.name,
                    "color": sheet.tab_color.and_then(|colour| colour.hex(&wb.theme)),
                    "hidden": sheet.visibility != Visibility::Visible,
                })
            })
            .collect();
        let selection = &document.selection;
        let label =
            |entry: Option<&gridcraft_engine::HistoryEntry>| entry.map(|entry| entry.label.clone());
        json!({
            "revision": document.revision,
            "sheets": sheets,
            "sheet": document.sheet_index(),
            "active": [selection.active.row, selection.active.col],
            "ranges": selection.ranges.iter().map(corners).collect::<Vec<_>>(),
            "cell": self.cell(),
            "edge": self.edge(),
            "undo": label(document.undo.last()),
            "redo": label(document.redo.last()),
            "dirty": document.is_dirty(),
            "copying": self.session.clipboard.is_some(),
            "window": window,
        })
    }

    pub fn window(&mut self) -> Json {
        self.paper = self.on_pages();
        self.drawn()
    }

    fn drawn(&mut self) -> Json {
        let now = self.now();
        let moved_only = matches!((self.sent, now), (Some(old), Some(new)) if old.same_book(new));
        if !moved_only {
            self.rules = gridcraft_engine::cf::CfCache::new();
        }
        self.sent = now;
        let mut rules = std::mem::take(&mut self.rules);
        let mut drawn = self.document().map_or(Json::Null, |document| {
            window(
                &document.wb,
                document.sheet_index(),
                self.language,
                &mut rules,
                self.place,
                self.paper.as_ref(),
                &self.looks,
            )
        });
        self.rules = rules;
        if drawn.is_object() {
            drawn["pages"] = self.breaks();
            drawn["paper"] = self.leaves().unwrap_or_default();
        }
        drawn
    }

    pub(crate) fn sheet(&self) -> Option<&Sheet> {
        let document = self.document().ok()?;
        document.wb.sheet(document.sheet_index())
    }

    fn edge(&self) -> Option<[f64; 4]> {
        let document = self.document().ok()?;
        let sheet = self.sheet()?;
        let (active, range) = (document.selection.active, document.selection.ranges.last()?);
        let whole = range.end.row - range.start.row == LAST_ROW
            || range.end.col - range.start.col == LAST_COL;
        if whole || !range.contains(active) {
            return None;
        }
        let far = |from: u32, to: u32, at: u32| if at == from { to } else { from };
        let cell = CellRef {
            row: far(range.start.row, range.end.row, active.row),
            col: far(range.start.col, range.end.col, active.col),
        };
        Some(frame(sheet, self.paper.as_ref(), cell))
    }

    fn cell(&self) -> Json {
        let (Ok(document), Some(sheet)) = (self.document(), self.sheet()) else {
            return Json::Null;
        };
        let at = document.selection.active;
        let is_hidden = formula_hidden(&document.wb, sheet, at);
        let text = if is_hidden {
            String::new()
        } else {
            edit_text(&document.wb, sheet, at)
        };
        let formula = sheet.cell(at).is_some_and(|cell| cell.formula.is_some());
        let comment = sheet.comments.get(&at);
        let value = sheet.value(at);
        let code = document.wb.styles.get(sheet.style_id(at)).num_fmt.as_str();
        json!({
            "name": at.a1(),
            "frame": frame(sheet, self.paper.as_ref(), at),
            "text": self.language.edited(&text),
            "shown": self.language.shown(&value, code, &document.wb).text,
            "formula": formula,
            "error": value.as_error().is_some(),
            "list": self.has_list(),
            "link": sheet.hyperlinks.get(&at).map(|link| &link.target),
            "comment": comment.map(|comment| json!({ "author": comment.author, "text": comment.text, "threaded": comment.threaded })),
        })
    }

    pub fn status(&self) -> Json {
        let (Ok(document), Some(sheet)) = (self.document(), self.sheet()) else {
            return Json::Null;
        };
        let wb = &document.wb;
        let active = document.selection.active;
        let mut rules = gridcraft_engine::cf::CfCache::new();
        let at = document.sheet_index();
        let found = look(wb, at, sheet, active, &mut rules);
        let found_stats = stats(sheet, &document.selection.ranges);
        let code = found.style.num_fmt.as_str();
        let told = |value: Option<f64>| {
            value.map(|value| {
                let value = gridcraft_engine::core::Value::Number(value);
                self.language.shown(&value, code, wb).text
            })
        };
        let numbers = found_stats.numeric > 0;
        let table = sheet.table_at(active);
        json!({
            "stats": {
                "count": found_stats.count,
                "numeric": found_stats.numeric,
                "average": told(found_stats.average),
                "sum": told(numbers.then_some(found_stats.sum)),
                "least": told(numbers.then_some(found_stats.min)),
                "most": told(numbers.then_some(found_stats.max)),
            },
            "look": described(&found.style, found.fill, &wb.theme),
            "merged": sheet.merge_at(active).is_some(),
            "table": table.map(|table| json!({
                "name": table.name,
                "style": table.style,
                "headerRow": table.header_row,
                "totalRow": table.totals_row,
                "bandedRows": table.banded_rows,
                "bandedColumns": table.banded_cols,
                "firstColumn": table.first_col,
                "lastColumn": table.last_col,
                "filter": table.filter_button,
                "range": corners(&table.range),
            })),
            "pivot": sheet
                .pivots
                .iter()
                .find(|pivot| pivot.last_range.is_some_and(|range| range.contains(active)))
                .map(pivoted::told),
            "spark": sparks::told(sheet, active, &wb.theme),
            "filter": sheet.autofilter.is_some(),
            "frozen": sheet.freeze.is_some(),
            "protected": sheet.is_protected(),
            "gridlines": sheet.show_gridlines,
            "headings": sheet.show_headings,
            "formulas": sheet.show_formulas,
            "zeros": sheet.show_zeros,
            "zoom": sheet.zoom,
            "view": sheet.view.as_str(),
        })
    }
}
