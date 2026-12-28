use std::sync::Arc;

use gridcraft_engine::model::Workbook;
use serde_json::Value as Json;

use super::{Said, ids, is_ours, said, say};
use crate::Editor;

pub(crate) const MOVE: &str = "sheet.move";

fn words(book: &Workbook, at: usize) -> Vec<Said> {
    book.sheet(at).map_or_else(Vec::new, |sheet| {
        ids(sheet)
            .map(|(kind, id)| said(book, sheet, kind, id))
            .collect()
    })
}

fn source(book: &Workbook, sheet: &Json) -> Option<usize> {
    match sheet {
        Json::String(name) => book.sheet_index(name),
        Json::Null => Some(book.active_sheet()),
        at => at.as_u64().and_then(|at| usize::try_from(at).ok()),
    }
}

impl Editor {
    pub(crate) fn copy_sheet(&mut self, params: Json) -> Result<Json, String> {
        let book = &self.document()?.wb;
        let from = source(book, &params["sheet"]).filter(|_| book.names.iter().any(is_ours));
        let words = from.map_or_else(Vec::new, |from| words(book, from));
        let group = self.begin(MOVE)?;
        let done = self.named(MOVE, params).and_then(|value| {
            let document = self.session.doc_mut().map_err(|error| error.to_string())?;
            let book = Arc::make_mut(&mut document.wb);
            let at = book.active_sheet();
            let all: Vec<_> = book.sheet(at).into_iter().flat_map(ids).collect();
            for ((kind, id), said) in all.into_iter().zip(words) {
                say(book, at, kind, id, said);
            }
            Ok(value)
        });
        self.end(group, done)
    }
}
