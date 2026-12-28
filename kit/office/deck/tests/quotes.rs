use office_deck::{Editor, TYPE};
use serde_json::json;

const PITCH: &[u8] = include_bytes!("../../../../plugins/office/templates/pitch-de.pptx");

fn typed(speech: &str) -> Result<String, String> {
    let mut editor = Editor::open("pitch.pptx", PITCH, None)?;
    editor.speak(speech);
    let slide = editor.run("slide.inspect", &json!({ "index": 0 }))?;
    let shapes = slide["value"]["shapes"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let title = shapes
        .iter()
        .find(|shape| shape["text"].as_str() == Some("Ideen für morgen"))
        .ok_or("no title")?;
    editor.run("text.edit", &json!({ "id": title["id"] }))?;
    editor.run("edit.selectAll", &json!({}))?;
    for sign in ["\"", "ja", "\""] {
        editor.run(TYPE, &json!({ "text": sign }))?;
    }
    let slide = editor.run("slide.inspect", &json!({ "index": 0 }))?;
    let shapes = slide["value"]["shapes"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let found = shapes.iter().find(|shape| shape["id"] == title["id"]);
    Ok(found
        .and_then(|shape| shape["text"].as_str())
        .unwrap_or_default()
        .to_owned())
}

#[test]
fn quotes_follow_the_language_of_the_text() -> Result<(), String> {
    assert_eq!(typed("de")?, "„ja“");
    assert_eq!(typed("en")?, "„ja“");
    Ok(())
}

#[test]
fn quotes_follow_the_language_of_the_person_when_the_text_names_none() -> Result<(), String> {
    const BLANK: &[u8] = include_bytes!("../../../../plugins/office/assets/blank.pptx");
    for (speech, quoted) in [("de", "„ja“"), ("en", "“ja”")] {
        let mut editor = Editor::open("blank.pptx", BLANK, None)?;
        editor.speak(speech);
        for sign in ["\"", "ja", "\""] {
            editor.run(TYPE, &json!({ "text": sign }))?;
        }
        let slide = editor.run("slide.inspect", &json!({ "index": 0 }))?;
        assert_eq!(slide["value"]["shapes"][0]["text"], quoted);
    }
    Ok(())
}

#[test]
fn typing_on_a_new_slide_writes_its_title_and_leaves_a_written_one_alone() -> Result<(), String> {
    let mut editor = Editor::open("pitch.pptx", PITCH, None)?;
    let titles = |editor: &mut Editor, index: usize| -> Result<Vec<String>, String> {
        let slide = editor.run("slide.inspect", &json!({ "index": index }))?;
        let shapes = slide["value"]["shapes"].as_array().cloned();
        let written = shapes.unwrap_or_default().into_iter();
        Ok(written
            .filter_map(|shape| shape["text"].as_str().map(str::to_owned))
            .collect())
    };
    let before = titles(&mut editor, 0)?;
    editor.run(TYPE, &json!({ "text": "Nein" }))?;
    assert_eq!(titles(&mut editor, 0)?, before);
    editor.run("slide.new", &json!({}))?;
    for sign in ["H", "a", "fen"] {
        editor.run(TYPE, &json!({ "text": sign }))?;
    }
    assert_eq!(titles(&mut editor, 1)?, ["Hafen"]);
    Ok(())
}
