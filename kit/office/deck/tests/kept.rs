use office_deck::{Editor, POINT};
use serde_json::{Value, json};

type Done = Result<(), String>;

const PITCH: &[u8] = include_bytes!("../../../../plugins/office/templates/pitch-de.pptx");
const CHART: &str = "insert.chart";
const DIAGRAM: &str = "insert.smartArt";
const TABLE: &str = "insert.table";

fn holding(insert: &str) -> Result<Editor, String> {
    let mut editor = Editor::open("a.pptx", PITCH)?;
    let params = json!({ "kind": "basicBlockList", "items": ["A", "B"], "rows": 3, "cols": 3 });
    let chart = json!({ "kind": "columnClustered" });
    editor.run(insert, if insert == CHART { &chart } else { &params })?;
    Ok(editor)
}

fn is_grey(editor: &Editor, id: &str) -> bool {
    let grey = editor.disabled();
    grey.as_array().is_some_and(|all| all.contains(&json!(id)))
}

fn looks() -> Vec<(&'static str, Value)> {
    vec![
        ("arrange.rotateRight", json!({})),
        ("arrange.flipHorizontal", json!({})),
        ("shape.sizePosition", json!({ "rot": 30 })),
        ("shape.change", json!({ "preset": "ellipse" })),
        ("shape.fill", json!({ "color": "FF0000" })),
        ("shape.line", json!({ "width": 3 })),
        ("shape.effects", json!({ "shadow": "outer" })),
        ("shape.quickStyle", json!({ "index": 3 })),
        ("format.textWarp", json!({ "preset": "textWave1" })),
        ("format.direction", json!({ "dir": "rotate90" })),
    ]
}

#[test]
fn a_chart_a_diagram_and_a_table_refuse_what_the_file_cannot_hold() -> Done {
    for insert in [CHART, DIAGRAM, TABLE] {
        for (id, params) in looks() {
            let mut editor = holding(insert)?;
            let before = editor.status()["shape"].take();
            let sized = id == "shape.sizePosition";
            assert!(sized || is_grey(&editor, id), "{insert} {id}");
            assert!(editor.run(id, &params).is_err(), "{insert} {id}");
            assert_eq!(editor.status()["shape"], before, "{insert} {id}");
        }
    }
    Ok(())
}

#[test]
fn letters_are_formatted_where_the_file_holds_them() -> Done {
    for insert in [CHART, DIAGRAM, TABLE] {
        let editor = holding(insert)?;
        assert_eq!(is_grey(&editor, "format.bold"), insert != TABLE, "{insert}");
        assert_eq!(is_grey(&editor, "format.color"), insert == DIAGRAM);
        assert!(!is_grey(&editor, "shape.altText"));
        assert!(!is_grey(&editor, "arrange.sendToBack"));
    }
    let mut editor = holding(TABLE)?;
    let id = editor.view()["shapes"][0]["id"].take();
    editor.run("text.edit", &json!({ "id": id, "cell": [0, 0] }))?;
    assert!(!is_grey(&editor, "format.direction"));
    Ok(())
}

#[test]
fn a_chart_has_no_handle_to_turn_it_and_a_shape_beside_it_keeps_its_fill() -> Done {
    let mut editor = holding(CHART)?;
    let shape = editor.view()["shapes"][0].take();
    assert!(shape["rotate"].is_null());
    let place = &shape["place"];
    let middle = |from: &str, size: &str| {
        place[from].as_f64().unwrap_or_default() + place[size].as_f64().unwrap_or_default() / 2.0
    };
    let above = place["y"].as_f64().unwrap_or_default();
    let mut at = middle("x", "w");
    for (kind, y) in [("down", above - 24.0), ("drag", above), ("up", above)] {
        let mods = json!({ "shift": false, "alt": false, "cmd": false });
        let event = json!({ "kind": kind, "x": at, "y": y, "mods": mods, "tol": 12.0 });
        editor.run(POINT, &json!({ "events": [event] }))?;
        at += 60.0;
    }
    editor.run("selection.select", &json!({ "id": shape["id"] }))?;
    assert_eq!(editor.status()["shape"]["place"]["rot"], json!(0.0));

    editor.run("shape.insert", &json!({ "preset": "ellipse" }))?;
    assert!(!is_grey(&editor, "arrange.rotateRight"));
    editor.run(
        "selection.select",
        &json!({ "id": shape["id"], "toggle": true }),
    )?;
    assert!(is_grey(&editor, "arrange.rotateRight"));
    assert!(!is_grey(&editor, "shape.fill"));
    Ok(())
}
