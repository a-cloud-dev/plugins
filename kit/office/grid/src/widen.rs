use gridcraft_engine::core::{RangeRef, Value};
use serde_json::json;

use crate::Editor;

const LETTER: f32 = 7.0;
const EDGE: f32 = 6.0;

impl Editor {
    pub(crate) fn widened(&mut self) -> Result<(), String> {
        let document = self.document()?;
        let at = document.selection.active;
        let Some(sheet) = document.wb.sheet(document.sheet_index()) else {
            return Ok(());
        };
        let value = sheet.value(at);
        let code = document.wb.styles.get(sheet.style_id(at)).num_fmt.as_str();
        let fixed = sheet.cols.get(&at.col).is_some_and(|line| line.custom);
        if fixed || code == "General" || !matches!(value, Value::Number(_)) {
            return Ok(());
        }
        let shown = self.language.shown(&value, code, &document.wb).text;
        let (before, letters) = (sheet.col_width(at.col), shown.chars().count());
        if letters as f32 * LETTER + EDGE <= before {
            return Ok(());
        }
        let column = RangeRef::cols(at.col, at.col).a1();
        self.session
            .run("home.autofitColumnWidth", json!({ "cols": column }))?;
        let index = self.document()?.sheet_index();
        let document = self.session.doc_mut().map_err(|error| error.to_string())?;
        let sheet = std::sync::Arc::make_mut(&mut document.wb).sheet_mut(index);
        if let Some(line) = sheet.and_then(|sheet| sheet.cols.get_mut(&at.col)) {
            line.size = line.size.map(|size| size.max(before));
        }
        Ok(())
    }
}
