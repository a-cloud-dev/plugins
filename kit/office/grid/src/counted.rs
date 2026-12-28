use gridcraft_engine::model::Sheet;
use serde_json::{Value as Json, json};

use crate::editor::Editor;

fn filled(sheet: &Sheet) -> usize {
    let cells = sheet.cells.iter();
    cells.filter(|(_, cell)| !cell.value.is_empty()).count()
}

impl Editor {
    pub(crate) fn count_filled(&mut self, id: &str, value: &mut Json) {
        if id != "review.workbookStatistics" {
            return;
        }
        if let Ok(document) = self.document() {
            let cells: usize = document.wb.sheets.iter().map(|sheet| filled(sheet)).sum();
            value["workbook"]["cellsWithData"] = json!(cells);
        }
    }
}
