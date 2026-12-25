use gridcraft_engine::core::CellRef;
use serde_json::{Value as Json, json};

use crate::editor::Editor;

pub(crate) const STEP: &str = "surface.step";
pub(crate) const HOME: &str = "surface.home";

#[derive(Clone, Copy)]
pub(crate) struct Row {
    sheet: usize,
    at: (u32, u32),
    from: u32,
}

const FARTHEST: u32 = 10_000;

fn shown(from: u32, is_hidden: impl Fn(u32) -> bool) -> u32 {
    (from..from.saturating_add(FARTHEST))
        .find(|at| !is_hidden(*at))
        .unwrap_or(from)
}

impl Editor {
    pub(crate) fn step(&mut self, then: &str) -> Result<Json, String> {
        let (dr, dc) = match then {
            "down" => (1, 0),
            "up" => (-1, 0),
            "right" => (0, 1),
            "left" => (0, -1),
            _ => return Ok(Json::Null),
        };
        if !self.alone() {
            let params = json!({ "forward": dr + dc > 0, "byRow": dc != 0 });
            return self.session.run("selection.next", params);
        }
        let before = self.place()?;
        let held = self
            .row
            .filter(|row| (row.sheet, row.at) == (before.0, before.1));
        let from = held.map_or(before.1.1, |row| row.from);
        if let (true, Some(row)) = (dc == 0, held) {
            self.row = None;
            let line = if dr > 0 {
                before.1.0.saturating_add(1)
            } else {
                before.1.0.saturating_sub(1)
            };
            let name = CellRef {
                row: line,
                col: row.from,
            };
            return self
                .session
                .run("selection.set", json!({ "range": name.a1() }));
        }
        let done = self
            .session
            .run("selection.move", json!({ "dr": dr, "dc": dc }))?;
        let (sheet, at) = self.place()?;
        self.row = (dc != 0).then_some(Row { sheet, at, from });
        Ok(done)
    }

    pub(crate) fn home(&mut self, params: &Json) -> Result<Json, String> {
        let is_told = |name: &str| params[name].as_bool().unwrap_or_default();
        let selection = &self.document()?.selection;
        let (active, edge) = (selection.active, selection.moving_end());
        let sheet = self.sheet().ok_or("there is no sheet")?;
        let (top, left) = sheet.freeze.unwrap_or_default();
        let from = if is_told("extend") { edge } else { active };
        let row = if is_told("far") {
            shown(top, |row| sheet.is_row_hidden(row))
        } else {
            from.row
        };
        let to = CellRef {
            row,
            col: shown(left, |col| sheet.is_col_hidden(col)),
        };
        let range = if is_told("extend") {
            format!("{}:{}", active.a1(), to.a1())
        } else {
            to.a1()
        };
        let active = if is_told("extend") { active } else { to };
        let place = json!({ "range": range, "active": active.a1() });
        self.session.run("selection.set", place)
    }

    fn place(&self) -> Result<(usize, (u32, u32)), String> {
        let document = self.document()?;
        let at = document.selection.active;
        Ok((document.sheet_index(), (at.row, at.col)))
    }

    fn alone(&self) -> bool {
        let (Ok(document), Some(sheet)) = (self.document(), self.sheet()) else {
            return false;
        };
        let [range] = document.selection.ranges.as_slice() else {
            return false;
        };
        range.start == range.end || sheet.merge_at(range.start) == Some(*range)
    }
}
