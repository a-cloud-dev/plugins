use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};

use crate::Editor;

#[path = "../../tests/round.rs"]
mod common;
#[path = "../../tests/tiles.rs"]
mod shades;

use common::{Done, Tried, everything};
use shades::tiles;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.docx");
const COMMANDS: &str = include_str!("../tests/round.json");
const WIDTH: u32 = 400;
const PARTS: &str = "wordcraft:embedded.parts";
const NAME: &str = "a.docx";
const PICTURE: &str = "iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAIAAABLbSncAAAAIElEQVR4nGP8z4AAjEgcJgYcgHQJRgYGhMH//zPSwg4AlEMFDGvWFHAAAAAASUVORK5CYII=";
const DRAWN: [&str; 3] = ["picture", "chart", "diagram"];

fn shown(value: &mut Value, media: &BTreeMap<String, Value>) {
    match value {
        Value::Object(all) => {
            for (key, one) in all.iter_mut() {
                match one.as_str().and_then(|name| media.get(name)) {
                    Some(bytes) if key == "media" => *one = bytes.clone(),
                    _ => shown(one, media),
                }
            }
        }
        Value::Array(all) => all.iter_mut().for_each(|one| shown(one, media)),
        _ => {}
    }
}

impl Tried for Editor {
    fn made(kind: &str) -> Done<Self> {
        let mut editor = Self::open(NAME, BLANK, None)?;
        let mut run = |id: &str, params: Value| editor.run(id, &params).map(drop);
        run("text.insert", json!({ "text": "Erster Satz hier." }))?;
        run("text.newParagraph", json!({}))?;
        run("text.insert", json!({ "text": "Zweiter Absatz mit Text." }))?;
        match kind {
            "picture" => run("insert.picture", json!({ "data": PICTURE }))?,
            "shape" => run("insert.shape", json!({ "kind": "rectangle" }))?,
            "chart" => run("insert.chart", json!({ "type": "column" }))?,
            "diagram" => run(
                "insert.smartArt",
                json!({ "layout": "process", "items": ["A", "B"] }),
            )?,
            "table" | "cells" | "rows" => {
                run("insert.table", json!({ "rows": 3, "cols": 3 }))?;
                run("text.insert", json!({ "text": "Zelle" }))?;
            }
            "box" => {
                run("insert.textBox", json!({}))?;
                run("text.insert", json!({ "text": "Im Kasten" }))?;
            }
            "header" => {
                run("insert.editHeader", json!({}))?;
                run("text.insert", json!({ "text": "Kopf" }))?;
            }
            "cited" => run(
                "references.citation",
                json!({ "source": { "tag": "A", "kind": "book", "author": "B", "title": "C" } }),
            )?,
            "headed" => run("styles.apply", json!({ "style": "Heading1" }))?,
            "note" => run("references.footnote", json!({ "text": "Note" }))?,
            _ => {}
        }
        match kind {
            "text" | "header" => run("select.paragraph", json!({}))?,
            "cells" => run("table.selectRow", json!({}))?,
            "rows" => {
                run("caret.down", json!({}))?;
                run("text.insert", json!({ "text": "Abend" }))?;
            }
            _ => {}
        }
        if DRAWN.contains(&kind) && editor.view()["object"].is_null() {
            editor.run("select.objects", &json!({ "index": 0 }))?;
        }
        Ok(editor)
    }

    fn again(kind: &str) -> Done<Self> {
        let first = <Self as Tried>::made(kind)?;
        let mut editor = first.reopened()?;
        editor.session.sel = first.session.sel.clone();
        Ok(editor)
    }

    fn reopened(&self) -> Done<Self> {
        Self::open(NAME, &self.save(NAME)?, None)
    }

    fn content(&self) -> Done<Value> {
        let mut all = serde_json::to_value(&self.session.doc).map_err(|error| error.to_string())?;
        let media = all["media"].take();
        let media = serde_json::from_value(media).unwrap_or_default();
        shown(&mut all, &media);
        if let Some(parts) = self.session.doc.passthrough.get(PARTS) {
            let parts = String::from_utf8_lossy(parts);
            let parts: BTreeSet<_> = parts.lines().collect();
            all["passthrough"][PARTS] = json!(parts);
        }
        Ok(all)
    }

    fn seen(&mut self, _kind: &str) -> Done<Value> {
        let sizes = self.view()["pages"].take();
        let sizes = sizes.as_array().into_iter().flatten().enumerate();
        let sizes: Vec<_> = sizes
            .filter_map(|(at, page)| Some((at, page[0].as_f64()?, page[1].as_f64()?)))
            .collect();
        let mut pages = Vec::new();
        for (at, width, height) in sizes {
            let tall = (f64::from(WIDTH) * height / width) as u32;
            let area = [0.0, 0.0, width as f32, height as f32];
            let drawn = self.paint(at, area, [WIDTH, tall], false);
            let drawn = drawn.ok_or("a page is not drawn")?;
            pages.push(tiles(&drawn, WIDTH as usize));
        }
        Ok(json!(pages))
    }

    fn press(&mut self, _kind: &str, id: &str, params: &Value) -> Done {
        self.run(id, params).map(drop)
    }
}

#[test]
fn what_every_command_does_is_in_the_file_when_it_opens_again() -> Done {
    everything::<Editor>(COMMANDS)
}
