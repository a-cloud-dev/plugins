use serde_json::{Value, json};

use crate::Editor;

#[path = "../../tests/round.rs"]
mod common;

use common::{Done, Tried, everything};

const BOOK: &[u8] = include_bytes!("../../../../plugins/office/templates/budget-de.xlsx");
const COMMANDS: &str = include_str!("../tests/round.json");
const NAME: &str = "a.xlsx";
const DOT: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
const ROWS: [[&str; 3]; 5] = [
    ["Name", "Menge", "Preis"],
    ["Eins", "10", "1.5"],
    ["Zwei", "20", "2.5"],
    ["Drei", "30", "3.5"],
    ["Eins", "40", "4.5"],
];

fn dressed(value: &mut Value, styles: &Value) {
    match value {
        Value::Object(all) => {
            for (key, one) in all.iter_mut() {
                match one.as_u64().and_then(|at| usize::try_from(at).ok()) {
                    Some(at) if key == "style" => *one = styles[at].clone(),
                    _ => dressed(one, styles),
                }
            }
        }
        Value::Array(all) => all.iter_mut().for_each(|one| dressed(one, styles)),
        _ => {}
    }
}

fn book(editor: &Editor) -> Done<Value> {
    let mut all =
        serde_json::to_value(&editor.document()?.wb).map_err(|error| error.to_string())?;
    let styles = all["styles"]["styles"].take();
    dressed(&mut all["sheets"], &styles);
    Ok(all)
}

impl Tried for Editor {
    fn made(kind: &str) -> Done<Self> {
        let mut editor = Self::open(NAME, BOOK, None)?;
        editor.run("home.insertSheet", &json!({ "before": 1 }))?;
        for (row, texts) in ROWS.iter().enumerate() {
            for (column, text) in ["A", "B", "C"].iter().zip(texts) {
                let cell = format!("{column}{}", row + 1);
                editor.run("cell.set", &json!({ "cell": cell, "input": text }))?;
            }
        }
        editor.run("selection.set", &json!({ "range": "A1:C5" }))?;
        let (id, params) = match kind {
            "inner" => ("selection.set", json!({ "range": "B3" })),
            "chart" => ("insert.chart", json!({ "type": "column" })),
            "picture" => (
                "insert.picture",
                json!({ "base64": DOT, "mime": "image/png" }),
            ),
            "shape" => ("insert.shape", json!({ "kind": "rectangle" })),
            "box" => ("insert.textBox", json!({ "text": "Hallo" })),
            "table" => ("insert.table", json!({ "range": "A1:C5", "header": true })),
            "pivot" => ("insert.pivotTable", json!({ "source": "A1:C5" })),
            _ => return Ok(editor),
        };
        editor.run(id, &params)?;
        if kind == "pivot" {
            for (field, area) in [("Name", "rows"), ("Menge", "values")] {
                editor.run("pivot.addField", &json!({ "field": field, "area": area }))?;
            }
        }
        Ok(editor)
    }

    fn reopened(&self) -> Done<Self> {
        Self::open(NAME, &self.save(NAME)?, None)
    }

    fn content(&self) -> Done<Value> {
        book(self)
    }

    fn again(kind: &str) -> Done<Self> {
        let first = Self::made(kind)?;
        let mut editor = first.reopened()?;
        let sheet = first.document()?.sheet_index();
        editor.run("sheet.activate", &json!({ "sheet": sheet }))?;
        let range = match kind {
            "inner" => "B3",
            "pivot" => "A3",
            _ => "A1:C5",
        };
        editor.run("selection.set", &json!({ "range": range }))?;
        Ok(editor)
    }

    fn press(&mut self, kind: &str, id: &str, params: &Value) -> Done {
        let (list, word) = match kind {
            "chart" => ("charts", "chart"),
            "picture" => ("images", "image"),
            _ => ("shapes", "shape"),
        };
        let sheet = self.document()?.sheet_index();
        let mut params = params.clone();
        if let Some(held) = book(self)?["sheets"][sheet][list].get(0) {
            params["id"] = held["id"].clone();
            params["kind"] = json!(word);
            params[word] = held["id"].clone();
        }
        self.run(id, &params).map(drop)
    }
}

#[test]
fn what_every_command_does_is_in_the_file_when_it_opens_again() -> Done {
    everything::<Editor>(COMMANDS)
}
