use office_word::Editor;
use serde_json::json;

const GERMAN: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.docx");
const ENGLISH: &[u8] = include_bytes!("../../../../plugins/office/templates/report-en.docx");

#[test]
fn text_without_a_dictionary_is_named_and_mended_with_its_looks() -> Result<(), String> {
    let mut editor = Editor::open("blank.docx", GERMAN, None)?;
    editor.run("text.insert", &json!({ "text": "Äpfel sind " }))?;
    editor.run("format.bold", &json!({}))?;
    editor.run("text.insert", &json!({ "text": "Fehlerr." }))?;
    let texts = editor.run("surface.texts", &json!({}))?;
    let list = texts["value"].as_array().cloned().unwrap_or_default();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["text"], "Äpfel sind Fehlerr.");
    assert_eq!(list[0]["lang"], "de-DE");
    let place = &list[0]["place"];
    let mended = json!({ "place": place, "start": 11, "old": "Fehlerr", "new": "Fehler" });
    editor.run("surface.mend", &mended)?;
    assert!(editor.run("surface.mend", &mended).is_err());
    let texts = editor.run("surface.texts", &json!({}))?;
    assert_eq!(texts["value"][0]["text"], "Äpfel sind Fehler.");
    editor.run("caret.docEnd", &json!({}))?;
    let look = editor.run("format.state", &json!({}))?;
    assert_eq!(look["value"]["bold"], true);
    let taken = json!({ "place": place, "start": 0, "old": "Äpfel ", "new": "" });
    editor.run("surface.mend", &taken)?;
    let texts = editor.run("surface.texts", &json!({}))?;
    assert_eq!(texts["value"][0]["text"], "sind Fehler.");
    editor.run("edit.undo", &json!({}))?;
    editor.run("edit.undo", &json!({}))?;
    let texts = editor.run("surface.texts", &json!({}))?;
    assert_eq!(texts["value"][0]["text"], "Äpfel sind Fehlerr.");
    Ok(())
}

#[test]
fn text_with_a_dictionary_is_left_to_the_engine() -> Result<(), String> {
    let mut editor = Editor::open("report.docx", ENGLISH, None)?;
    let texts = editor.run("surface.texts", &json!({}))?;
    assert_eq!(texts["value"], json!([]));
    Ok(())
}
