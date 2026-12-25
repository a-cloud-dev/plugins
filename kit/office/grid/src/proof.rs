use std::collections::HashMap;

use gridcraft_engine::core::{CellRef, Value};
use gridcraft_engine::model::{Shape, ShapeKind, Sheet};
use office_bridge::SLIPS;
use serde_json::{Value as Json, json};

use crate::editor::Editor;
use crate::language::Language;
use crate::margins::{bare, margins, mended};

const TEXTS: &str = "surface.texts";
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

fn beside(sheet: &Sheet) -> impl Iterator<Item = Json> + '_ {
    let notes = sheet.comments.iter().filter(|(_, held)| !held.threaded);
    let notes = notes.filter(|(_, held)| worth(&held.text)).map(
        |(at, held)| json!({ "cell": at.a1(), "text": held.text, "times": 1, "lang": null, "note": true }),
    );
    let shapes = sheet.shapes.iter().filter(|shape| written(shape));
    notes.chain(shapes.map(|shape| {
        json!({ "cell": shape.anchor.cell.a1(), "text": shape.text, "times": 1, "lang": null, "shape": shape.id })
    }))
}

fn written(shape: &Shape) -> bool {
    matches!(shape.kind, ShapeKind::TextBox | ShapeKind::WordArt) && worth(&shape.text)
}

fn cells(sheet: &Sheet, text: &str, to: &str) -> Option<(&'static str, Json)> {
    let first = sheet.cells.iter().find(|(_, cell)| {
        let same = matches!(&cell.value, Value::Text(held) if &**held == text);
        same && cell.formula.is_none()
    });
    let with = if to.is_empty() {
        String::new()
    } else {
        format!("{AS_TEXT}{to}")
    };
    let what = literally(&sheet.input_text(first?.0));
    let whole =
        json!({ "what": what, "with": with, "matchCase": true, "wholeCell": true, "all": true });
    Some(("edit.replace", whole))
}

fn change(sheet: &Sheet, params: &Json, text: &str, to: &str) -> Option<(&'static str, Json)> {
    if let Some(id) = params["shape"].as_u64() {
        let same = |shape: &&Shape| u64::from(shape.id) == id && shape.text == text;
        sheet.shapes.iter().find(same)?;
        return Some(("shape.setText", json!({ "id": id, "text": to })));
    }
    if let Some(edge) = params["edge"].as_str() {
        return Some(("pageLayout.headerFooter", mended(sheet, edge, text, to)?));
    }
    if params["note"] != true {
        return cells(sheet, text, to);
    }
    let at = CellRef::parse(params["cell"].as_str()?)?;
    let note = sheet.comments.get(&at)?;
    (!note.threaded && note.text == text)
        .then(|| ("review.newNote", json!({ "cell": at.a1(), "text": to })))
}

impl Editor {
    fn usual(&self) -> &str {
        self.speller.spoken().unwrap_or(match self.language {
            Language::German => "de-DE",
            Language::English => "en-US",
        })
    }

    pub fn wanted(&self) -> Vec<&'static str> {
        self.speller.wanted([self.usual()])
    }

    pub fn teach(&mut self, name: &str, list: &[u8]) -> Result<(), String> {
        self.speller.teach(name, list)
    }

    pub(crate) fn proofed(&mut self, id: &str, params: &Json) -> Option<Result<Json, String>> {
        match id {
            TEXTS if self.speller.knows(self.usual()) => Some(Ok(json!([]))),
            TEXTS => Some(self.texts()),
            SLIPS => Some(self.slips()),
            _ => self.speller.told(id, params).map(Ok),
        }
    }

    fn slips(&self) -> Result<Json, String> {
        let sheet = self.document()?.wb.active().ok_or("no such sheet")?;
        let mut texts = self.texts()?;
        if let Some(texts) = texts.as_array_mut() {
            texts.extend(margins(sheet));
        }
        let mut list = Vec::new();
        for held in texts.as_array().into_iter().flatten() {
            let text = held["text"].as_str().unwrap_or_default();
            let runs = [(0..text.len(), Some(self.usual().to_owned()))];
            let plain = held["edge"].is_string().then(|| bare(text));
            for (place, lang) in self.speller.slips(plain.as_deref().unwrap_or(text), &runs) {
                let mut slip = held.clone();
                let before = text.get(..place.start).unwrap_or_default();
                slip["start"] = json!(before.chars().count());
                slip["word"] = json!(text.get(place));
                slip["lang"] = json!(lang);
                list.push(slip);
            }
        }
        Ok(Json::Array(list))
    }

    fn texts(&self) -> Result<Json, String> {
        let document = self.document()?;
        let sheet = document.wb.active().ok_or("no such sheet")?;
        let cells = texts(sheet).into_iter().map(|found| {
            json!({ "cell": found.cell, "text": found.text, "times": found.times, "lang": null })
        });
        Ok(cells.chain(beside(sheet)).collect())
    }

    pub(crate) fn mend(&mut self, params: &Json) -> Result<Json, String> {
        let (Some(text), Some(to)) = (params["text"].as_str(), params["to"].as_str()) else {
            return Err("nothing to mend".to_string());
        };
        let sheet = self.document()?.wb.active().ok_or("no such sheet")?;
        let (id, whole) =
            change(sheet, params, text, to).ok_or("the text has changed meanwhile")?;
        self.apply(id, whole)
    }
}
