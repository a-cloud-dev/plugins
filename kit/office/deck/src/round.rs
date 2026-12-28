use std::collections::BTreeMap;

use serde_json::{Value, json};

use crate::Editor;

#[path = "../../tests/round.rs"]
mod common;

use common::{Done, Tried, everything};

const PITCH: &[u8] = include_bytes!("../../../../plugins/office/templates/pitch-de.pptx");
const COMMANDS: &str = include_str!("../tests/round.json");
const NAME: &str = "a.pptx";
const PICTURE: &str = "iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAIAAABLbSncAAAAIElEQVR4nGP8z4AAjEgcJgYcgHQJRgYGhMH//zPSwg4AlEMFDGvWFHAAAAAASUVORK5CYII=";

fn grasped(editor: &mut Editor, kind: &str) -> Done {
    if kind == "slide" {
        return Ok(());
    }
    let slide = editor.run("slide.inspect", &json!({ "index": 0 }))?;
    let shapes = slide["value"]["shapes"].as_array().cloned();
    let last = shapes.unwrap_or_default().pop().unwrap_or_default();
    let id = &last["id"];
    let (command, params) = match kind {
        "words" => ("text.edit", json!({ "id": id })),
        "table" => ("text.edit", json!({ "id": id, "cell": [0, 0] })),
        _ => ("selection.select", json!({ "id": id })),
    };
    editor.run(command, &params)?;
    if kind == "words" {
        editor.run("text.selectAll", &json!({}))?;
    }
    Ok(())
}

type Names = BTreeMap<u64, Value>;

fn names(list: &Value, within: &str) -> Names {
    let list = list.as_array().into_iter().flatten();
    let all: Vec<_> = match within {
        "" => list.collect(),
        within => list
            .flat_map(|one| one[within].as_array())
            .flatten()
            .collect(),
    };
    let named = |(at, one): (usize, &Value)| Some((one["id"].as_u64()?, json!([at, one["name"]])));
    all.into_iter().enumerate().filter_map(named).collect()
}

fn unnumbered(value: &mut Value, layouts: &Names, media: &Names) {
    match value {
        Value::Object(held) => {
            for key in ["id", "nextId", "raw"] {
                held.remove(key);
            }
            for (key, names) in [("layout", layouts), ("media", media)] {
                let name = held.get(key).and_then(Value::as_u64);
                if let Some(name) = name.and_then(|id| names.get(&id)) {
                    held.insert(key.into(), name[0].clone());
                }
            }
            for one in held.values_mut() {
                unnumbered(one, layouts, media);
            }
        }
        Value::Array(all) => {
            for one in all {
                unnumbered(one, layouts, media);
            }
        }
        _ => {}
    }
}

impl Tried for Editor {
    fn made(kind: &str) -> Done<Self> {
        let mut editor = Self::open(NAME, PITCH)?;
        let items = json!({ "kind": "basicBlockList", "items": ["A", "B"] });
        let (id, params) = match kind {
            "slide" => return Ok(editor),
            "picture" => (
                "insert.picture",
                json!({ "data": PICTURE, "name": "four.png" }),
            ),
            "chart" => ("insert.chart", json!({ "type": "columnClustered" })),
            "pie" => ("insert.chart", json!({ "type": "pie" })),
            "diagram" => ("insert.smartArt", items),
            "table" => ("insert.table", json!({ "rows": 3, "cols": 3 })),
            _ => ("shape.insert", json!({ "preset": "rect" })),
        };
        editor.run(id, &params)?;
        if ["shape", "words", "animated", "shaped"].contains(&kind) {
            grasped(&mut editor, "words")?;
            editor.run("text.insert", &json!({ "text": "Hallo Welt" }))?;
        }
        grasped(&mut editor, kind)?;
        if kind == "animated" {
            editor.run("animation.add", &json!({ "effect": "wipe" }))?;
        }
        Ok(editor)
    }

    fn again(kind: &str) -> Done<Self> {
        let mut editor = <Self as Tried>::made(kind)?.reopened()?;
        grasped(&mut editor, kind)?;
        Ok(editor)
    }

    fn reopened(&self) -> Done<Self> {
        Self::open(NAME, &self.save(NAME)?)
    }

    fn content(&self) -> Done<Value> {
        let state = self.state().ok_or("nothing is open")?;
        let mut content = serde_json::to_value(&*state.doc).map_err(|error| error.to_string())?;
        let layouts = names(&content["masters"], "layouts");
        let media = names(&content["media"], "");
        for one in content["media"].as_array_mut().into_iter().flatten() {
            one["name"].take();
        }
        unnumbered(&mut content, &layouts, &media);
        Ok(content)
    }

    fn press(&mut self, _kind: &str, id: &str, params: &Value) -> Done {
        self.run(id, params).map(drop)
    }
}

#[test]
fn what_every_command_does_is_in_the_file_when_it_opens_again() -> Done {
    everything::<Editor>(COMMANDS)
}
