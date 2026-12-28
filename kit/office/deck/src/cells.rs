use std::sync::Arc;

use deckcraft_engine::model::text::TextDir;
use deckcraft_engine::model::{ShapeId, ShapeKind};
use deckcraft_engine::{DocState, HistoryEntry};
use serde_json::{Value, json};

use crate::Editor;

const DIRECTION: &str = "format.direction";
const ANCHOR: &str = "format.anchor";
const ALIGN: &str = "table.cellAlign";
const LABEL: &str = "Text Direction";

type Block = ((usize, usize), (usize, usize));

fn table_at(state: &DocState) -> Option<(ShapeId, Option<Block>)> {
    let selection = &state.selection;
    let caret = selection.text.as_ref().filter(|text| !text.notes);
    let caret = caret.map(|text| (text.shape, text.cell.map(|cell| (cell, cell))));
    let range = selection.cells.map(|(id, from, to)| (id, Some((from, to))));
    let whole = match selection.shapes[..] {
        [id] => Some((id, None)),
        _ => None,
    };
    let (id, block) = range.or(caret).or(whole)?;
    let is_table = matches!(state.shape(id)?.kind, ShapeKind::Table(_));
    is_table.then_some((id, block))
}

fn direction(params: &Value) -> Option<TextDir> {
    match params["dir"].as_str() {
        Some("rotate90") => Some(TextDir::Vertical),
        Some("rotate270") => Some(TextDir::Vertical270),
        Some("stacked") => Some(TextDir::Stacked),
        _ => None,
    }
}

fn is_within(block: Option<Block>, (row, col): (usize, usize)) -> bool {
    block.is_none_or(|(from, to)| {
        let rows = from.0.min(to.0)..=from.0.max(to.0);
        let cols = from.1.min(to.1)..=from.1.max(to.1);
        rows.contains(&row) && cols.contains(&col)
    })
}

pub fn is_for_cells(state: &DocState, id: &str) -> bool {
    [DIRECTION, ANCHOR].contains(&id) && table_at(state).is_some()
}

impl Editor {
    pub(crate) fn of_cells(&mut self, id: &str, params: &Value) -> Option<Result<Value, String>> {
        let state = self.state()?;
        if !is_for_cells(state, id) {
            return None;
        }
        if id == ANCHOR {
            return Some(
                self.run_alone(ALIGN, params)
                    .map(|mut done| done["value"].take()),
            );
        }
        let (table, block) = table_at(state)?;
        let before = HistoryEntry {
            label: LABEL.into(),
            doc: state.doc.clone(),
            selection: state.selection.clone(),
            vertex_kind: None,
        };
        let turned = self.session.edit(|document, selection| {
            let slide = document.slides.get_mut(selection.slide);
            let shape = slide.and_then(|slide| Arc::make_mut(slide).shape_mut(table));
            if let Some(ShapeKind::Table(table)) = shape.map(|shape| &mut shape.kind) {
                for (row, cells) in table.rows.iter_mut().enumerate() {
                    for (col, cell) in cells.cells.iter_mut().enumerate() {
                        if is_within(block, (row, col)) {
                            cell.vertical = direction(params);
                        }
                    }
                }
            }
            Ok(json!({}))
        });
        if let Some(state) = self.session.active_mut() {
            state.history.undo.push(before);
            state.history.redo.clear();
        }
        Some(turned.map_err(|error| error.to_string()))
    }
}
