use office_deck::{Editor, TYPE};
use serde_json::json;

const PITCH: &[u8] = include_bytes!("../../../../plugins/office/templates/pitch-de.pptx");

fn typed(speech: &str) -> Result<String, String> {
    let mut editor = Editor::open("pitch.pptx", PITCH)?;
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
fn quotes_follow_the_language_of_the_person_when_the_text_names_none() -> Result<(), String> {
    assert_eq!(typed("de")?, "„ja“");
    assert_eq!(typed("en")?, "“ja”");
    Ok(())
}
