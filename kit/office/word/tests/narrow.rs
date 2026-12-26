use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use office_word::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), Box<dyn std::error::Error>>;

const PICTURE: &[u8] = include_bytes!("four.png");
const SCREEN: f64 = 280.0;
const BEFORE: &str = "After";

fn written() -> Result<Editor, Box<dyn std::error::Error>> {
    let mut editor = Editor::open("note.txt", b"Before\nAfter", None)?;
    editor.run("caret.docEnd", &json!({}))?;
    let data = STANDARD.encode(PICTURE);
    editor.run("insert.picture", &json!({ "data": data, "width": 440 }))?;
    Ok(editor)
}

fn narrow(editor: &mut Editor) -> Result<Value, String> {
    editor.run("surface.flow", &json!({ "width": SCREEN }))?;
    Ok(editor.view())
}

fn width(view: &Value) -> f64 {
    view["object"]["w"].as_f64().unwrap_or_default()
}

fn size(editor: &mut Editor) -> Result<Value, String> {
    Ok(editor.run("surface.picture", &json!({}))?["value"]["size"].clone())
}

fn select(editor: &mut Editor, before: usize) -> Result<Value, String> {
    let place = |off: usize| json!({ "story": "body", "path": [1], "off": off });
    let range = json!({ "anchor": place(before), "focus": place(before + 3) });
    editor.run("select.range", &range)?;
    Ok(editor.view())
}

#[test]
fn a_wide_picture_fits_the_screen_and_keeps_its_size_in_the_file() -> Outcome {
    let mut editor = written()?;
    let paper = select(&mut editor, BEFORE.len())?;
    let own = size(&mut editor)?;
    assert!(width(&paper) > 400.0, "{paper}");
    let shown = narrow(&mut editor)?;
    let object = &shown["object"];
    let right = object["x"].as_f64().unwrap_or_default() + width(&shown);
    assert!(width(&shown) > 200.0 && right <= SCREEN, "{object}");
    assert_eq!(size(&mut editor)?, own);
    editor.run("surface.flow", &json!({}))?;
    assert_eq!(width(&editor.view()), width(&paper));
    Ok(())
}

#[test]
fn a_picture_shown_smaller_stays_so_while_somebody_writes_beside_it() -> Outcome {
    let mut editor = written()?;
    narrow(&mut editor)?;
    let small = width(&select(&mut editor, BEFORE.len())?);
    assert!(small > 200.0 && small < SCREEN);
    for (written, letter) in ["a", "b", " ", "c"].into_iter().enumerate() {
        let start = json!({ "story": "body", "path": [1], "off": 0 });
        editor.run("caret.set", &json!({ "pos": start }))?;
        editor.run("text.insert", &json!({ "text": letter }))?;
        editor.run("caret.down", &json!({}))?;
        let shown = select(&mut editor, BEFORE.len() + written + 1)?;
        assert_eq!(width(&shown), small, "after {letter}: {shown}");
    }
    Ok(())
}

#[test]
fn a_picture_made_smaller_on_a_narrow_screen_shrinks_by_the_same_share() -> Outcome {
    let mut editor = written()?;
    narrow(&mut editor)?;
    let small = select(&mut editor, BEFORE.len())?;
    let own = size(&mut editor)?;
    let half = |side: &Value| side.as_f64().unwrap_or_default() / 2.0;
    let object = &small["object"];
    editor.run(
        "arrange.bounds",
        &json!({ "width": half(&object["w"]), "height": half(&object["h"]) }),
    )?;
    let after = size(&mut editor)?;
    for side in [0, 1] {
        let off = after[side].as_f64().unwrap_or_default() - half(&own[side]);
        assert!(off.abs() < 1.0, "{after} of {own}");
    }
    Ok(())
}
