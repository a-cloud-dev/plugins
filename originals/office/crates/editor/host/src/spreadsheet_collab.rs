use crate::EditorError;
use crate::host::{CommittedOp, Outcome, PendingOp};
use crate::spreadsheet::SpreadsheetEditor;
use gridcraft_engine::core::{CellRef, RangeRef, split_areas, split_sheet};
use serde_json::{Map, Value, json};

const AT: &str = "@at";

const EXCLUSIVE: &[&str] = &[
    "home.insertRows",
    "home.insertColumns",
    "home.deleteRows",
    "home.deleteColumns",
    "home.insertCells",
    "home.deleteCells",
    "home.insertCopiedCells",
    "home.insertSheet",
    "home.deleteSheet",
    "sheet.rename",
    "sheet.move",
    "sheet.moveColumns",
    "data.sort",
    "data.sortAscending",
    "data.sortDescending",
    "data.removeDuplicates",
];

pub(crate) fn class_of(id: &str, undoable: bool) -> &'static str {
    if !undoable || id == "edit.undo" || id == "edit.redo" {
        "local"
    } else if EXCLUSIVE.contains(&id) {
        "exclusive"
    } else {
        "anchored"
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Axis {
    Row,
    Col,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Effect {
    Shift {
        sheet: String,
        axis: Axis,
        at: u32,
        removed: u32,
        added: u32,
    },
    Rename {
        from: String,
        to: String,
    },
    Dropped {
        sheet: String,
    },
    None,
}

#[derive(Clone, Debug)]
pub(crate) struct Applied {
    pub seq: i64,
    pub author: String,
    pub effect: Effect,
}

fn index(cell: &CellRef, axis: Axis) -> u32 {
    match axis {
        Axis::Row => cell.row,
        Axis::Col => cell.col,
    }
}

fn with_index(cell: CellRef, axis: Axis, value: u32) -> CellRef {
    match axis {
        Axis::Row => CellRef {
            row: value,
            col: cell.col,
        },
        Axis::Col => CellRef {
            row: cell.row,
            col: value,
        },
    }
}

fn start_through(i: u32, at: u32, removed: u32, added: u32) -> u32 {
    if i < at {
        i
    } else if i >= at.saturating_add(removed) {
        i - removed + added
    } else {
        at
    }
}

fn end_through(i: u32, at: u32, removed: u32, added: u32) -> Option<u32> {
    if i < at {
        Some(i)
    } else if i >= at.saturating_add(removed) {
        Some(i - removed + added)
    } else {
        at.checked_sub(1)
    }
}

fn range_through(
    range: RangeRef,
    axis: Axis,
    at: u32,
    removed: u32,
    added: u32,
) -> Option<RangeRef> {
    let start = start_through(index(&range.start, axis), at, removed, added);
    let end = end_through(index(&range.end, axis), at, removed, added)?;
    (start <= end).then(|| {
        RangeRef::new(
            with_index(range.start, axis, start),
            with_index(range.end, axis, end),
        )
    })
}

fn parse_areas(text: &str) -> Vec<RangeRef> {
    split_areas(text)
        .into_iter()
        .filter_map(|area| RangeRef::parse(split_sheet(area).1))
        .collect()
}

fn format_areas(ranges: &[RangeRef]) -> String {
    ranges
        .iter()
        .map(RangeRef::a1)
        .collect::<Vec<_>>()
        .join(",")
}

fn map_areas(text: &str, effect: &Effect) -> String {
    let Effect::Shift {
        axis,
        at,
        removed,
        added,
        ..
    } = effect
    else {
        return text.to_string();
    };
    let mapped: Vec<RangeRef> = parse_areas(text)
        .into_iter()
        .filter_map(|r| range_through(r, *axis, *at, *removed, *added))
        .collect();
    if mapped.is_empty() {
        let origin = with_index(CellRef { row: 0, col: 0 }, *axis, *at);
        return origin.a1();
    }
    format_areas(&mapped)
}

fn same_sheet(effect: &Effect, sheet: &str) -> bool {
    matches!(effect, Effect::Shift { sheet: s, .. } if s == sheet)
}

fn rows_or_cols(params: &Value, key: &str, fallback: RangeRef, axis: Axis) -> (u32, u32) {
    let range = params
        .get(key)
        .and_then(Value::as_str)
        .and_then(|t| RangeRef::parse(split_sheet(t).1))
        .unwrap_or(fallback);
    (
        index(&range.start, axis),
        index(&range.end, axis)
            .saturating_sub(index(&range.start, axis))
            .saturating_add(1),
    )
}

impl SpreadsheetEditor {
    pub(crate) fn active_sheet_name(&self) -> String {
        self.session
            .active()
            .and_then(|d| d.wb.sheets.get(d.wb.active_sheet()).map(|s| s.name.clone()))
            .unwrap_or_default()
    }

    pub(crate) fn anchor_params(&self, params: Value) -> Value {
        let Value::Object(mut fields) = params else {
            return params;
        };
        let selection = self.selection();
        fields.insert(
            AT.into(),
            json!({
                "sheet": self.active_sheet_name(),
                "ranges": format_areas(&selection.ranges),
                "active": selection.active.a1(),
            }),
        );
        Value::Object(fields)
    }

    fn effect_of(&self, id: &str, params: &Value, sheet: &str) -> Effect {
        let current = self.selection().current();
        let shift = |axis, key, grow: bool| {
            let (at, count) = rows_or_cols(params, key, current, axis);
            let count = params
                .get("count")
                .and_then(Value::as_u64)
                .and_then(|c| u32::try_from(c).ok())
                .filter(|_| grow && axis == Axis::Row)
                .unwrap_or(count);
            Effect::Shift {
                sheet: sheet.to_string(),
                axis,
                at,
                removed: if grow { 0 } else { count },
                added: if grow { count } else { 0 },
            }
        };
        match id {
            "home.insertRows" => shift(Axis::Row, "rows", true),
            "home.deleteRows" => shift(Axis::Row, "rows", false),
            "home.insertColumns" => shift(Axis::Col, "cols", true),
            "home.deleteColumns" => shift(Axis::Col, "cols", false),
            "home.deleteSheet" => Effect::Dropped {
                sheet: params
                    .get("sheet")
                    .and_then(Value::as_str)
                    .unwrap_or(sheet)
                    .to_string(),
            },
            "sheet.rename" => Effect::Rename {
                from: params
                    .get("sheet")
                    .and_then(Value::as_str)
                    .unwrap_or(sheet)
                    .to_string(),
                to: params
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string(),
            },
            _ => Effect::None,
        }
    }

    fn concurrent(&self, op: &CommittedOp) -> Vec<Effect> {
        self.applied
            .iter()
            .filter(|a| a.seq > op.base_seq && a.author != op.author)
            .map(|a| a.effect.clone())
            .collect()
    }

    fn map_param(fields: &mut Map<String, Value>, key: &str, sheet: &str, effects: &[Effect]) {
        let Some(text) = fields.get(key).and_then(Value::as_str) else {
            return;
        };
        let (named, body) = split_sheet(text);
        if named.is_some_and(|n| n != sheet) {
            return;
        }
        let mut mapped = body.to_string();
        for effect in effects.iter().filter(|e| same_sheet(e, sheet)) {
            mapped = map_areas(&mapped, effect);
        }
        fields.insert(key.into(), Value::String(mapped));
    }

    pub(crate) fn apply_committed_op(&mut self, op: &CommittedOp) -> Result<Outcome, EditorError> {
        self.apply_op(
            Some(op.seq),
            op.base_seq,
            &op.author,
            &op.command,
            &op.params,
        )
    }

    pub(crate) fn apply_pending_op(&mut self, op: &PendingOp) -> Result<Outcome, EditorError> {
        if self.pending.is_none() {
            self.pending = self.session.active().cloned();
        }
        self.apply_op(None, op.base_seq, &op.author, &op.command, &op.params)
    }

    pub(crate) fn rewind_pending_op(&mut self) -> Result<Outcome, EditorError> {
        let changed = self.pending.is_some();
        if let (Some(saved), Some(doc)) = (self.pending.take(), self.session.active_mut()) {
            *doc = saved;
            doc.undo.clear();
            doc.redo.clear();
        }
        if changed {
            self.revision += 1;
        }
        self.run_checked("sheet.activate", json!({"sheet": self.active_sheet_name()}))
    }

    fn apply_op(
        &mut self,
        seq: Option<i64>,
        base_seq: i64,
        author: &str,
        command: &str,
        params: &Value,
    ) -> Result<Outcome, EditorError> {
        let op = CommittedOp {
            seq: seq.unwrap_or(i64::MAX),
            base_seq,
            author: author.to_string(),
            name: String::new(),
            command: command.to_string(),
            params: params.clone(),
        };
        let op = &op;
        let mut fields = match &op.params {
            Value::Object(f) => f.clone(),
            _ => Map::new(),
        };
        let at = fields.remove(AT);
        let effects = self.concurrent(op);
        let mut sheet = at
            .as_ref()
            .and_then(|a| a["sheet"].as_str())
            .map_or_else(|| self.active_sheet_name(), str::to_string);
        for effect in &effects {
            match effect {
                Effect::Rename { from, to } if *from == sheet => sheet.clone_from(to),
                Effect::Dropped { sheet: gone } if *gone == sheet => return self.unchanged(),
                _ => {}
            }
        }
        if let Some(Value::String(named)) = fields.get("sheet").cloned() {
            let renamed = effects.iter().fold(named, |n, e| match e {
                Effect::Rename { from, to } if *from == n => to.clone(),
                _ => n,
            });
            fields.insert("sheet".into(), Value::String(renamed));
        }
        for key in ["cell", "range"] {
            Self::map_param(&mut fields, key, &sheet, &effects);
        }
        if let Some(at) = &at {
            self.place(at, &sheet, &effects)?;
        }
        let params = Value::Object(fields);
        let effect = self.effect_of(&op.command, &params, &sheet);
        let outcome = self.run_checked(&op.command, params)?;
        if seq.is_some() {
            self.applied.push(Applied {
                seq: op.seq,
                author: op.author.clone(),
                effect,
            });
        }
        Ok(outcome)
    }

    fn place(&mut self, at: &Value, sheet: &str, effects: &[Effect]) -> Result<(), EditorError> {
        let ranges = at["ranges"].as_str().unwrap_or("A1");
        let active = at["active"].as_str().unwrap_or("A1");
        let (mut ranges, mut active) = (ranges.to_string(), active.to_string());
        for effect in effects.iter().filter(|e| same_sheet(e, sheet)) {
            ranges = map_areas(&ranges, effect);
            active = map_areas(&active, effect);
            if let Some(first) = parse_areas(&active).first() {
                active = first.start.a1();
            }
        }
        self.run_checked("sheet.activate", json!({"sheet": sheet}))?;
        self.run_checked("selection.set", json!({"range": ranges, "active": active}))?;
        Ok(())
    }

    fn unchanged(&mut self) -> Result<Outcome, EditorError> {
        self.run_checked("sheet.activate", json!({"sheet": self.active_sheet_name()}))
    }
}
