use deckcraft_engine::DocState;
use deckcraft_engine::model::{Shape, ShapeKind};
use serde_json::Value;

use crate::Editor;
use crate::cells::is_for_cells;

const TURNS: [&str; 7] = [
    "arrange.rotateLeft",
    "arrange.rotateRight",
    "arrange.flipHorizontal",
    "arrange.flipVertical",
    "shape.rotate",
    "shape.flip",
    "shape.editPoints",
];
const LOOKS: [&str; 8] = [
    "shape.change",
    "shape.fill",
    "shape.line",
    "shape.effects",
    "shape.quickStyle",
    "shape.adjust",
    "shape.merge",
    "format.textWarp",
];
const BOXES: [&str; 6] = [
    "format.anchor",
    "format.direction",
    "format.columns",
    "format.autofit",
    "format.margins",
    "format.wrap",
];
const NO_LETTERS: [&str; 4] = [
    "format.state",
    "format.ruler",
    "format.language",
    "format.languageAll",
];

pub fn is_frame(shape: &Shape) -> bool {
    let foreign = matches!(
        shape.kind,
        ShapeKind::Chart(_) | ShapeKind::Table(_) | ShapeKind::Opaque { .. }
    );
    foreign || shape.diagram.is_some()
}

fn is_table(shape: &Shape) -> bool {
    matches!(shape.kind, ShapeKind::Table(_))
}

fn holds(shape: &Shape, id: &str) -> bool {
    if !is_frame(shape) {
        return true;
    }
    let letters = id.starts_with("format.") && !NO_LETTERS.contains(&id);
    match &shape.kind {
        _ if LOOKS.contains(&id) => false,
        ShapeKind::Table(_) => !BOXES.contains(&id),
        ShapeKind::Chart(_) => !letters || id == "format.color",
        _ => !letters,
    }
}

fn chosen(state: &DocState) -> impl Iterator<Item = &Shape> {
    let ids = state.selection.shapes.iter();
    ids.filter_map(|id| state.shape(*id))
}

pub fn refuses(state: &DocState, id: &str) -> bool {
    if BOXES.contains(&id) && chosen(state).any(is_table) {
        return !is_for_cells(state, id);
    }
    let selection = &state.selection;
    let turned = TURNS.contains(&id) && chosen(state).any(is_frame);
    let written = selection.text.is_some() || selection.cells.is_some();
    let dressed = chosen(state).next().is_none() || chosen(state).any(|shape| holds(shape, id));
    turned || !(dressed || written && !LOOKS.contains(&id))
}

impl Editor {
    pub(crate) fn frames_hold(&self, id: &str, params: &Value) -> Result<(), String> {
        let turned = params.get("rot").is_some().then_some("shape.rotate");
        let refused = self.state().is_some_and(|state| {
            let mut asked = [Some(id), turned].into_iter().flatten();
            asked.any(|id| refuses(state, id))
        });
        match refused {
            true => Err(format!(
                "{id} is not kept for a chart, a diagram or a table"
            )),
            false => Ok(()),
        }
    }
}
