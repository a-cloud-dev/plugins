use std::error::Error;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use office_word::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), Box<dyn Error>>;

const FOUR_COLOURS: &[u8] = include_bytes!("four.png");

fn with_picture() -> Result<Editor, Box<dyn Error>> {
    let mut editor = Editor::open("new.txt", b"", None)?;
    let data = STANDARD.encode(FOUR_COLOURS);
    editor.run("insert.picture", &json!({ "data": data, "width": 200.0 }))?;
    editor.run("caret.docStart", &json!({}))?;
    editor.run("caret.right", &json!({ "extend": true }))?;
    Ok(editor)
}

fn held(editor: &mut Editor) -> Result<Value, Box<dyn Error>> {
    Ok(editor.run("surface.picture", &json!({}))?["value"].take())
}

#[test]
fn a_cropped_picture_says_what_is_cut_away_and_keeps_its_scale() -> Outcome {
    let mut editor = with_picture()?;
    assert_eq!(held(&mut editor)?["crop"], json!([0.0, 0.0, 0.0, 0.0]));
    let cut = json!({ "left": 0.25, "top": 0.0, "right": 0.25, "bottom": 0.5, "width": 100.0, "height": 100.0 });
    editor.run("picture.crop", &cut)?;
    let picture = held(&mut editor)?;
    assert_eq!(picture["crop"], json!([0.25, 0.0, 0.25, 0.5]));
    assert_eq!(picture["size"], json!([100.0, 100.0]));
    let saved = editor.save("again.docx")?;
    let mut again = Editor::open("again.docx", &saved, None)?;
    again.run("caret.right", &json!({ "extend": true }))?;
    assert_eq!(held(&mut again)?["crop"], json!([0.25, 0.0, 0.25, 0.5]));
    editor.run("edit.undo", &json!({}))?;
    let before = held(&mut editor)?;
    assert_eq!(
        (&before["crop"], &before["size"]),
        (&json!([0.0, 0.0, 0.0, 0.0]), &json!([200.0, 200.0]))
    );
    Ok(())
}

#[test]
fn the_whole_picture_is_drawn_as_it_stands_on_the_page() -> Outcome {
    let mut editor = with_picture()?;
    let first = |editor: &Editor| editor.whole_picture(2, 2).map(|drawn| drawn[..4].to_vec());
    assert_eq!(first(&editor), Some(vec![255, 0, 0, 255]));
    editor.run("arrange.rotate", &json!({ "direction": "flipHorizontal" }))?;
    assert_eq!(held(&mut editor)?["flipped"], json!([true, false]));
    assert_eq!(first(&editor), Some(vec![0, 255, 0, 255]));
    Ok(())
}

#[test]
fn text_is_no_picture() -> Outcome {
    let mut editor = Editor::open("new.txt", b"Harbour", None)?;
    assert_eq!(held(&mut editor)?, Value::Null);
    assert_eq!(editor.whole_picture(2, 2), None);
    Ok(())
}

#[test]
fn a_chosen_picture_tells_its_description_and_whether_it_is_decoration() -> Outcome {
    let mut editor = with_picture()?;
    let told = |editor: &mut Editor| {
        let object = editor.view()["object"].take();
        (object["alt"].clone(), object["decorative"].clone())
    };
    assert_eq!(told(&mut editor), (json!(""), json!(false)));
    let said = json!({ "text": "Vier Farben", "decorative": true });
    editor.run("object.altText", &said)?;
    assert_eq!(told(&mut editor), (json!("Vier Farben"), json!(true)));
    let saved = editor.save("again.docx")?;
    let mut again = Editor::open("again.docx", &saved, None)?;
    again.run("caret.right", &json!({ "extend": true }))?;
    assert_eq!(told(&mut again), (json!("Vier Farben"), json!(true)));
    Ok(())
}
