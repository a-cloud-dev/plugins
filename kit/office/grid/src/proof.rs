use std::collections::HashMap;

use gridcraft_engine::core::Value;
use gridcraft_engine::model::Sheet;
use serde_json::{Value as Json, json};

use crate::editor::Editor;

pub(crate) const TEXTS: &str = "surface.texts";
pub(crate) const MEND: &str = "surface.mend";

const LEAST: usize = 2;
const AS_TEXT: char = '\'';
const WILD: &[char] = &['*', '?', '~'];

struct Found {
    cell: String,
    text: String,
    times: usize,
}

fn worth(text: &str) -> bool {
    text.chars().filter(|sign| sign.is_alphabetic()).count() >= LEAST
}

fn texts(sheet: &Sheet) -> Vec<Found> {
    let mut list: Vec<Found> = Vec::new();
    let mut known: HashMap<&str, usize> = HashMap::new();
    for (at, cell) in sheet.cells.iter() {
        let Value::Text(text) = &cell.value else {
            continue;
        };
        if cell.formula.is_some() || !worth(text) || sheet.spill_anchor(at).is_some() {
            continue;
        }
        let place = *known.entry(text).or_insert(list.len());
        match list.get_mut(place) {
            Some(found) => found.times += 1,
            None => list.push(Found {
                cell: at.a1(),
                text: text.to_string(),
                times: 1,
            }),
        }
    }
    list
}

fn literally(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for sign in text.chars() {
        if WILD.contains(&sign) {
            out.push('~');
        }
        out.push(sign);
    }
    out
}

impl Editor {
    pub(crate) fn texts(&self) -> Result<Json, String> {
        let document = self.document()?;
        let sheet = document.wb.active().ok_or("no such sheet")?;
        let list: Vec<Json> = texts(sheet)
            .into_iter()
            .map(|found| json!({ "cell": found.cell, "text": found.text, "times": found.times, "lang": null }))
            .collect();
        Ok(Json::Array(list))
    }

    pub(crate) fn mend(&mut self, params: &Json) -> Result<Json, String> {
        let (Some(text), Some(to)) = (params["text"].as_str(), params["to"].as_str()) else {
            return Err("nothing to mend".to_string());
        };
        let sheet = self.document()?.wb.active().ok_or("no such sheet")?;
        let written = sheet.cells.iter().find_map(|(at, cell)| {
            let same = matches!(&cell.value, Value::Text(held) if &**held == text);
            (same && cell.formula.is_none()).then(|| sheet.input_text(at))
        });
        let Some(written) = written else {
            return Err("the text has changed meanwhile".to_string());
        };
        let with = if to.is_empty() {
            String::new()
        } else {
            format!("{AS_TEXT}{to}")
        };
        let whole = json!({
            "what": literally(&written), "with": with, "matchCase": true, "wholeCell": true, "all": true,
        });
        self.apply("edit.replace", whole)
    }
}
