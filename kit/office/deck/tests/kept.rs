use std::io::{Cursor, Read};

use office_deck::{Editor, POINT};
use serde_json::{Value, json};

type Done = Result<(), String>;

const PITCH: &[u8] = include_bytes!("../../../../plugins/office/templates/pitch-de.pptx");
const CHART: &str = "insert.chart";
const DIAGRAM: &str = "insert.smartArt";
const TABLE: &str = "insert.table";

fn holding(insert: &str) -> Result<Editor, String> {
    let mut editor = Editor::open("a.pptx", PITCH, None)?;
    let params = json!({ "kind": "basicBlockList", "items": ["A", "B"], "rows": 3, "cols": 3 });
    let chart = json!({ "kind": "columnClustered" });
    editor.run(insert, if insert == CHART { &chart } else { &params })?;
    Ok(editor)
}

fn part(bytes: &[u8], name: &str) -> String {
    let mut text = String::new();
    let package = zip::ZipArchive::new(Cursor::new(bytes)).ok();
    if let Some(mut package) = package
        && let Ok(mut file) = package.by_name(name)
    {
        file.read_to_string(&mut text).unwrap_or_default();
    }
    text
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
            if insert == TABLE && id == "format.direction" {
                continue;
            }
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

#[test]
fn a_table_turns_and_places_its_text_and_refuses_what_belongs_to_a_box() -> Done {
    let mut editor = holding(TABLE)?;
    let id = editor.status()["shape"]["data"]["id"].take();
    editor.run("text.edit", &json!({ "id": id, "cell": [1, 1] }))?;
    editor.run("format.direction", &json!({ "dir": "rotate90" }))?;
    editor.run("format.anchor", &json!({ "anchor": "bottom" }))?;
    let turned = |editor: &mut Editor, row: usize| {
        let bytes = editor.save("a.pptx").unwrap_or_default();
        let slide = part(&bytes, "ppt/slides/slide1.xml");
        let cell = slide.split("</a:tc>").nth(row * 3 + 1).unwrap_or_default();
        let properties = cell.split("<a:tcPr").nth(1).unwrap_or_default();
        properties.split('>').next().unwrap_or_default().to_owned()
    };
    let done = turned(&mut editor, 1);
    assert!(
        done.contains("vert=\"vert\"") && done.contains("anchor=\"b\""),
        "{done}"
    );
    assert_ne!(done, turned(&mut editor, 0));
    editor.run("edit.undo", &json!({}))?;
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(turned(&mut editor, 1), turned(&mut editor, 0));
    editor.run("edit.redo", &json!({}))?;
    editor.run("edit.redo", &json!({}))?;
    assert_eq!(turned(&mut editor, 1), done);
    for id in [
        "format.columns",
        "format.autofit",
        "format.margins",
        "format.wrap",
    ] {
        assert!(is_grey(&editor, id), "{id}");
        assert!(editor.run(id, &json!({ "count": 2 })).is_err(), "{id}");
    }
    Ok(())
}

#[test]
fn a_chart_in_one_colour_stays_so_and_becomes_colourful_again() -> Done {
    for kind in ["column", "pie", "line", "area", "stackedBar", "doughnut"] {
        let mut editor = Editor::open("a.pptx", PITCH, None)?;
        editor.run(CHART, &json!({ "type": kind }))?;
        let id = editor.status()["shape"]["data"]["id"].take();
        for palette in ["monochrome1", "colorful1", "monochrome1"] {
            let params = json!({ "id": id, "palette": palette });
            editor.run("chart.options", &params)?;
            let bytes = editor.save("a.pptx")?;
            editor = Editor::open("a.pptx", &bytes, None)?;
            let slide = editor.run("slide.inspect", &json!({ "index": 0 }))?;
            let shapes = slide["value"]["shapes"].as_array().cloned();
            let last = shapes.unwrap_or_default().pop().unwrap_or_default();
            editor.run("selection.select", &json!({ "id": last["id"] }))?;
            let held = editor.status()["shape"]["data"]["kind"]["palette"].take();
            assert_eq!(held, json!(palette), "{kind}");
        }
    }
    Ok(())
}
