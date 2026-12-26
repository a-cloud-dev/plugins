use gridcraft_engine::core::CellRef;
use gridcraft_engine::display::formula_hidden;
use serde_json::{Value as Json, json};

use crate::editor::Editor;

const EVALUATE: &str = "formulas.evaluateFormula";
const LISTS: &[&str] = &["formulas.watchWindow", "formulas.errorChecking"];

impl Editor {
    pub(crate) fn hidden_step(&self, id: &str, params: &Json) -> Option<Json> {
        if id != EVALUATE {
            return None;
        }
        let active = || self.document().ok().map(|held| held.selection.active.a1());
        let cell = params["cell"].as_str().map(str::to_owned).or_else(active)?;
        self.is_hidden(&cell, None)
            .then(|| json!({ "formula": Json::Null, "steps": [] }))
    }

    pub(crate) fn hide_formulas(&self, id: &str, value: &mut Json) {
        if !LISTS.contains(&id) {
            return;
        }
        let list = if value.is_array() {
            value.as_array_mut()
        } else {
            value["errors"].as_array_mut()
        };
        for entry in list.into_iter().flatten() {
            let cell = entry["cell"].as_str().unwrap_or_default();
            if self.is_hidden(cell, entry["sheet"].as_str()) {
                entry["formula"] = Json::Null;
            }
        }
    }

    fn is_hidden(&self, cell: &str, sheet: Option<&str>) -> bool {
        let Ok(document) = self.document() else {
            return false;
        };
        let (named, place) = match cell.rsplit_once('!') {
            Some((name, place)) => (Some(name.trim_matches('\'').replace("''", "'")), place),
            None => (sheet.map(str::to_owned), cell),
        };
        let index = match named {
            Some(name) => document.wb.sheet_index(&name),
            None => Some(document.sheet_index()),
        };
        let held = index.and_then(|index| document.wb.sheet(index));
        held.zip(CellRef::parse(&place.replace('$', "")))
            .is_some_and(|(sheet, at)| formula_hidden(&document.wb, sheet, at))
    }
}
