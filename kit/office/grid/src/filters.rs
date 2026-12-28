use std::sync::Arc;

use gridcraft_engine::core::{CellRef, RangeRef};
use gridcraft_engine::model::{AutoFilter, Sheet, Workbook};

use crate::Editor;

fn table(sheet: &Sheet, cell: CellRef) -> Option<usize> {
    let mut tables = sheet.tables.iter();
    tables.position(|table| table.header_row && table.range.contains(cell))
}

fn put_back(sheet: &mut Sheet) -> bool {
    let Some(filter) = &sheet.autofilter else {
        return true;
    };
    let Some(at) = table(sheet, filter.range.start) else {
        return false;
    };
    if let Some(filter) = sheet.autofilter.take() {
        sheet.tables[at].filter = filter.criteria;
    }
    true
}

fn take_up(sheet: &mut Sheet, at: usize) {
    let table = &mut sheet.tables[at];
    let Some(range) = table.data_range().filter(|_| !table.filter.is_empty()) else {
        return;
    };
    sheet.autofilter = Some(AutoFilter {
        range: RangeRef::new(table.range.start, range.end),
        criteria: std::mem::take(&mut table.filter),
    });
}

pub fn opened(book: &mut Workbook) {
    for sheet in &mut book.sheets {
        let held = sheet
            .tables
            .iter()
            .position(|table| !table.filter.is_empty());
        if let (Some(at), None) = (held, &sheet.autofilter) {
            take_up(Arc::make_mut(sheet), at);
        }
    }
}

impl Editor {
    pub(crate) fn at_hand(&mut self) {
        let Ok(document) = self.session.doc_mut() else {
            return;
        };
        let (cell, was_saved) = (document.selection.active, !document.is_dirty());
        let Some(sheet) = document.wb.sheet(document.sheet_index()) else {
            return;
        };
        let Some(at) = table(sheet, cell) else { return };
        let held = sheet.autofilter.as_ref();
        let is_here = held.is_some_and(|held| table(sheet, held.range.start) == Some(at));
        if is_here || held.is_none() && sheet.tables[at].filter.is_empty() {
            return;
        }
        let place = document.sheet_index();
        if let Some(sheet) = Arc::make_mut(&mut document.wb).sheet_mut(place)
            && put_back(sheet)
        {
            take_up(sheet, at);
        }
        if was_saved {
            document.saved = document.wb.clone();
        }
    }
}
