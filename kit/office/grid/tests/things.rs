use office_grid::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), String>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");

fn moves(editor: &mut Editor) -> Vec<Value> {
    let window = editor.window();
    let things = window["objects"].as_array().cloned().unwrap_or_default();
    things.iter().map(|thing| thing["moves"].clone()).collect()
}

#[test]
fn a_thing_tells_how_it_follows_its_cells() -> Outcome {
    let mut editor = Editor::open("blank-de.xlsx", BLANK, None)?;
    editor.run("insert.textBox", &json!({ "text": "Notiz" }))?;
    assert_eq!(moves(&mut editor), [json!("moveAndSize")]);
    let id = editor.window()["objects"][0]["id"].clone();
    editor.run(
        "object.setAnchorMode",
        &json!({ "kind": "shape", "id": id, "mode": "absolute" }),
    )?;
    assert_eq!(moves(&mut editor), [json!("absolute")]);
    Ok(())
}

#[test]
fn a_slicer_is_refused_because_the_file_would_not_hold_it() -> Outcome {
    let mut editor = Editor::open("blank-de.xlsx", BLANK, None)?;
    editor.run("cell.set", &json!({ "cell": "A1", "input": "Name" }))?;
    editor.run("insert.table", &json!({ "range": "A1:A3", "header": true }))?;
    let slicer = editor.run("table.insertSlicer", &json!({ "column": "Name" }));
    assert!(slicer.is_err());
    assert_eq!(moves(&mut editor), Vec::<Value>::new());
    Ok(())
}
