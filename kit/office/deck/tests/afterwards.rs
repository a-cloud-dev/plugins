use std::error::Error;
use std::io::{Cursor, Read};

use office_deck::Editor;
use serde_json::{Value, json};

type Outcome<T = ()> = Result<T, Box<dyn Error>>;

const PITCH: &[u8] = include_bytes!("../../../../plugins/office/templates/pitch-de.pptx");
const FOUR: &[u8] = include_bytes!("../../word/tests/four.png");
const NAME: &str = "a.pptx";

fn pictured() -> Outcome<Editor> {
    use base64::Engine;
    let data = base64::engine::general_purpose::STANDARD.encode(FOUR);
    let mut editor = Editor::open(NAME, PITCH, None)?;
    editor.run(
        "insert.picture",
        &json!({ "data": data, "name": "four.png" }),
    )?;
    Ok(editor)
}

fn last(editor: &mut Editor) -> Outcome<Value> {
    let slide = editor.run("slide.inspect", &json!({ "index": 0 }))?;
    let shapes = slide["value"]["shapes"].as_array().cloned();
    Ok(shapes.unwrap_or_default().pop().unwrap_or_default()["id"].take())
}

fn holds(file: &[u8], bytes: &[u8]) -> Outcome<bool> {
    let mut parts = zip::ZipArchive::new(Cursor::new(file))?;
    for at in 0..parts.len() {
        let mut part = Vec::new();
        parts.by_index(at)?.read_to_end(&mut part)?;
        if part.windows(bytes.len()).any(|some| some == bytes) {
            return Ok(true);
        }
    }
    Ok(false)
}

#[test]
fn a_picture_with_an_effect_is_reset_after_opening_again() -> Outcome {
    let mut editor = pictured()?;
    let plain = editor.small(0, 480);
    let effect = json!({ "effect": "artisticPhotocopy" });
    editor.run("picture.artisticEffect", &effect)?;
    let changed = editor.small(0, 480);
    assert_ne!(plain, changed);

    let mut again = Editor::open(NAME, &editor.save(NAME)?, None)?;
    assert_eq!(again.small(0, 480), changed);
    let id = last(&mut again)?;
    again.run("selection.select", &json!({ "id": id }))?;
    again.run("picture.reset", &json!({}))?;
    assert_eq!(again.small(0, 480), plain);
    Ok(())
}

#[test]
fn nothing_of_a_cropped_picture_is_left_after_compressing() -> Outcome {
    for effect in [false, true] {
        for all in [false, true] {
            let mut editor = pictured()?;
            if effect {
                let effect = json!({ "effect": "artisticPhotocopy" });
                editor.run("picture.artisticEffect", &effect)?;
            }
            editor.run("picture.crop", &json!({ "left": 0.5 }))?;
            assert!(holds(&editor.save(NAME)?, FOUR)?);
            let params = json!({ "all": all, "ppi": 220, "deleteCropped": true });
            editor.run("picture.compress", &params)?;
            let kept = holds(&editor.save(NAME)?, FOUR)?;
            assert!(!kept, "effect {effect}, all {all}");
            editor.run("edit.undo", &json!({}))?;
            assert!(holds(&editor.save(NAME)?, FOUR)?);
        }
    }
    Ok(())
}

#[test]
fn nothing_of_a_deleted_picture_is_left() -> Outcome {
    let mut editor = pictured()?;
    let effect = json!({ "effect": "artisticPhotocopy" });
    editor.run("picture.artisticEffect", &effect)?;
    let mut again = Editor::open(NAME, &editor.save(NAME)?, None)?;
    let id = last(&mut again)?;
    again.run("selection.select", &json!({ "id": id }))?;
    for mut editor in [editor, again] {
        assert!(holds(&editor.save(NAME)?, FOUR)?);
        editor.run("edit.delete", &json!({}))?;
        assert!(!holds(&editor.save(NAME)?, FOUR)?);
    }
    Ok(())
}
