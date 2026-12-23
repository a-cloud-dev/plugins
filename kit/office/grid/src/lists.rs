use gridcraft_engine::cmd::data::{
    filter_choices, filter_choices_params, filter_choices_selection,
};
use gridcraft_engine::cmd::slicer::slicer_items;
use gridcraft_engine::core::addr::col_to_letters;
use gridcraft_engine::model::{Sheet, Slicer, Workbook};
use gridcraft_engine::outline::{groups_with, max_level, summary_before};
use gridcraft_engine::selection::current_region;
use serde_json::{Value as Json, json};

use crate::editor::Editor;
use crate::language::Language;

const MOST_CHOICES: usize = 10_000;
const MOST_REMARKS: usize = 2_000;

pub(crate) fn readable(language: Language, text: &str) -> String {
    let number = text.contains(|letter: char| letter.is_ascii_digit())
        && text
            .chars()
            .all(|letter| letter.is_ascii_digit() || " .,-+%$€£()".contains(letter));
    match text {
        _ if number => language.general(text.to_string()),
        "TRUE" | "FALSE" => language.edited(text),
        _ => text.to_string(),
    }
}

pub(crate) fn tiles(wb: &Workbook, at: usize, slicer: &Slicer, language: Language) -> Json {
    slicer_items(wb, at, slicer)
        .into_iter()
        .take(MOST_CHOICES)
        .map(|(value, on)| json!([value, readable(language, &value), on]))
        .collect()
}

pub(crate) fn outline(sheet: &Sheet) -> Json {
    if !sheet.show_outline_symbols {
        return Json::Null;
    }
    let side = |rows: bool| {
        let lines = if rows { &sheet.rows } else { &sheet.cols };
        let before = summary_before(sheet, rows);
        let groups: Vec<Json> = groups_with(lines, before)
            .iter()
            .map(|group| {
                json!([
                    group.level,
                    group.start,
                    group.end,
                    group.summary(),
                    group.collapsed
                ])
            })
            .collect();
        json!({ "levels": max_level(lines), "groups": groups })
    };
    json!({ "rows": side(true), "cols": side(false) })
}

impl Editor {
    pub fn region(&self) -> Json {
        let (Ok(document), Some(sheet)) = (self.document(), self.sheet()) else {
            return Json::Null;
        };
        let range = current_region(sheet, document.selection.active);
        json!([
            range.start.row,
            range.start.col,
            range.end.row,
            range.end.col
        ])
    }

    pub fn choices(&self, column: u32) -> Json {
        let Ok(document) = self.document() else {
            return Json::Null;
        };
        let found = filter_choices(&document.wb, document.sheet_index(), column);
        let shown: Vec<Json> = found
            .iter()
            .take(MOST_CHOICES)
            .map(|choice| {
                let label = choice
                    .value
                    .is_some()
                    .then(|| readable(self.language, &choice.label));
                json!([label, choice.checked])
            })
            .collect();
        json!({ "choices": shown, "more": found.len() > MOST_CHOICES })
    }

    pub(crate) fn choose(&mut self, params: &Json) -> Result<Json, String> {
        let column = params["column"]
            .as_u64()
            .and_then(|column| u32::try_from(column).ok())
            .ok_or("no column was given")?;
        let checked: Vec<bool> = params["checked"]
            .as_array()
            .map(|list| list.iter().map(|on| on == true).collect())
            .unwrap_or_default();
        let params = {
            let document = self.document()?;
            let at = document.sheet_index();
            let mut choices = filter_choices(&document.wb, at, column);
            for (choice, on) in choices.iter_mut().zip(checked) {
                choice.checked = on;
            }
            let selection = filter_choices_selection(&document.wb, at, column, &choices);
            let checks: Vec<_> = selection
                .iter()
                .map(|choice| (choice, choice.checked))
                .collect();
            filter_choices_params(&col_to_letters(column), &checks)
        };
        self.session.run("data.filterBy", params)
    }

    pub fn remarks(&self) -> Json {
        let Ok(document) = self.document() else {
            return Json::Null;
        };
        document
            .wb
            .sheets
            .iter()
            .enumerate()
            .flat_map(|(at, sheet)| sheet.comments.iter().map(move |held| (at, held)))
            .take(MOST_REMARKS)
            .map(|(at, (cell, comment))| {
                json!({
                    "sheet": at,
                    "cell": cell.a1(),
                    "author": comment.author,
                    "text": comment.text,
                    "replies": comment.replies,
                    "dates": comment.dates,
                    "threaded": comment.threaded,
                    "resolved": comment.resolved,
                })
            })
            .collect()
    }
}
