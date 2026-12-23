use std::collections::HashMap;
use std::sync::Arc;

use gridcraft_engine::Session;
use gridcraft_engine::core::{CellRef, RangeRef, Value};
use gridcraft_engine::model::{Sheet, SheetUid, Workbook};

use serde_json::json;

use crate::language::Language;
use crate::plain::Plain;

const MOST_FITTED: u32 = 200;
const WIDEST: f32 = 320.0;

#[derive(Default)]
pub(crate) struct Kept {
    here: HashMap<CellRef, (String, String)>,
    elsewhere: HashMap<String, Option<String>>,
}

impl Kept {
    fn of(plain: &Plain, workbook: &Workbook, sheet: &Sheet) -> Self {
        let mut kept = Self::default();
        for (at, original) in plain.fields() {
            let written = plain.language.stored(workbook, sheet, at);
            if written == original {
                kept.elsewhere.insert(written, None);
                continue;
            }
            kept.elsewhere
                .entry(written.clone())
                .and_modify(|known| *known = known.take().filter(|known| known == original))
                .or_insert_with(|| Some(original.to_string()));
            kept.here.insert(at, (written, original.to_string()));
        }
        kept.elsewhere.retain(|_, original| original.is_some());
        kept
    }

    pub fn field(&self, at: CellRef, written: String) -> String {
        match self.here.get(&at) {
            Some((then, original)) if *then == written => original.clone(),
            _ => match self.elsewhere.get(&written) {
                Some(Some(original)) => original.clone(),
                _ => written,
            },
        }
    }
}

pub(crate) struct Source {
    name: String,
    plain: Plain,
    kept: Kept,
    sheet: Option<SheetUid>,
}

impl Source {
    pub fn new(name: &str, mut plain: Plain, workbook: &mut Workbook) -> Self {
        if let Some(sheet) = workbook.sheet_mut(0) {
            for (at, text) in plain.names() {
                sheet.set_value(at, Value::Text(text.into()));
            }
        }
        let sheet = workbook.sheet(0);
        let kept = sheet.map_or_else(Kept::default, |sheet| Kept::of(&plain, workbook, sheet));
        plain.settle(sheet.map_or(0, |sheet| sheet.csv_min_columns));
        Self {
            kept,
            sheet: sheet.map(|sheet| sheet.uid),
            name: name.to_string(),
            plain,
        }
    }

    fn write(&self, workbook: &Workbook) -> Result<Vec<u8>, String> {
        let own = |sheet: &&Sheet| Some(sheet.uid) == self.sheet;
        let sheets = workbook.sheets.iter().map(AsRef::as_ref);
        match sheets.clone().find(own).or_else(|| sheets.clone().next()) {
            Some(sheet) => self.plain.write(sheet, |at| {
                let written = self.plain.language.stored(workbook, sheet, at);
                self.kept.field(at, written)
            }),
            None => Ok(Vec::new()),
        }
    }
}

pub(crate) fn fitted(session: &mut Session) -> Result<(), String> {
    let document = session.doc_mut().map_err(|error| error.to_string())?;
    let used = document.wb.sheet(0).and_then(Sheet::used_range);
    let Some(used) = used.filter(|used| used.end.col < MOST_FITTED) else {
        return Ok(());
    };
    let columns = RangeRef::cols(0, used.end.col).a1();
    session.run("home.autofitColumnWidth", json!({ "cols": columns }))?;
    let document = session.doc_mut().map_err(|error| error.to_string())?;
    if let Some(sheet) = Arc::make_mut(&mut document.wb).sheet_mut(0) {
        let least = sheet.default_col_width;
        for line in sheet.cols.values_mut() {
            line.size = line.size.map(|size| size.clamp(least, WIDEST.max(least)));
        }
    }
    document.saved = document.wb.clone();
    document.undo.clear();
    Ok(())
}

pub(crate) fn written(
    name: &str,
    workbook: &Workbook,
    source: Option<&Source>,
    language: Language,
) -> Result<Vec<u8>, String> {
    if let Some(source) = source.filter(|source| source.name == name) {
        return source.write(workbook);
    }
    match workbook.sheet(workbook.active_sheet()) {
        Some(sheet) => Plain::exported(language, name)
            .write(sheet, |at| language.exported(workbook, sheet, at)),
        None => Ok(Vec::new()),
    }
}
