use office_deck::Editor;
use serde_json::{Value, json};

const PITCH: &[u8] = include_bytes!("../../../../plugins/office/templates/pitch-de.pptx");

fn texts(editor: &mut Editor) -> Result<Vec<Value>, String> {
    let texts = editor.run("office.texts", &json!({}))?;
    Ok(texts["value"].as_array().cloned().unwrap_or_default())
}

#[test]
fn every_text_of_the_slides_is_named_and_one_word_of_it_mended() -> Result<(), String> {
    let mut editor = Editor::open("pitch.pptx", PITCH, None)?;
    editor.run(
        "insert.table",
        &json!({ "rows": 2, "cols": 2, "data": [["Jahr", "Umsatzz"], ["1", "2"]] }),
    )?;
    let list = texts(&mut editor)?;
    assert!(list.iter().any(|entry| entry["text"] == "Ideen für morgen"));
    assert!(list.iter().any(|entry| entry["slide"] == 5));
    assert!(list.iter().all(|entry| entry["text"] != "1"));
    let cell = list
        .iter()
        .find(|entry| entry["text"] == "Umsatzz")
        .ok_or("the cell is missing")?;
    assert_eq!((&cell["row"], &cell["col"]), (&json!(0), &json!(1)));
    let mut change = cell.clone();
    change["start"] = json!(0);
    change["word"] = json!("Umsatzz");
    change["to"] = json!("Umsatz");
    editor.run("review.spellingChange", &change)?;
    let list = texts(&mut editor)?;
    assert!(list.iter().any(|entry| entry["text"] == "Umsatz"));
    assert!(list.iter().all(|entry| entry["text"] != "Umsatzz"));
    Ok(())
}

#[test]
fn speaker_notes_are_named_too_and_keep_their_look_when_a_word_is_mended() -> Result<(), String> {
    let mut editor = Editor::open("pitch.pptx", PITCH, None)?;
    let body = json!({ "paragraphs": [
        { "runs": [{ "text": "Erst " }, { "text": "gruessen", "props": { "bold": true } }] },
        { "runs": [{ "text": "Dann zeigen" }] },
    ] });
    editor.run("slide.notes", &json!({ "index": 1, "body": body }))?;
    let list = texts(&mut editor)?;
    let note = list
        .iter()
        .find(|entry| entry["text"] == "Erst gruessen")
        .ok_or("the note is missing")?;
    assert_eq!((&note["slide"], &note["shape"]), (&json!(1), &Value::Null));
    let mut place = note.clone();
    place["start"] = json!(5);
    let change = json!({ "text": "gruessen", "with": "grüßen", "matchCase": true, "at": place });
    editor.run("text.replace", &change)?;
    let bytes = editor.save("pitch.pptx")?;
    let mut again = Editor::open("pitch.pptx", &bytes, None)?;
    assert!(
        texts(&mut again)?
            .iter()
            .any(|entry| entry["text"] == "Erst grüßen")
    );
    again.run("slide.go", &json!({ "index": 1 }))?;
    let notes = again.run("slide.inspect", &json!({}))?;
    assert!(notes.to_string().contains("Dann zeigen"), "{notes}");
    Ok(())
}

#[test]
fn the_word_at_the_caret_changes_its_case_without_a_selection() -> Result<(), String> {
    let mut editor = Editor::open("pitch.pptx", PITCH, None)?;
    let made = editor.run("insert.textBox", &json!({ "text": "ein kleines wort" }))?;
    let id = &made["value"]["id"];
    for at in [4, 7] {
        editor.run("text.edit", &json!({ "id": id, "at": [0, at] }))?;
        editor.run("format.case", &json!({ "mode": "upper" }))?;
        assert!(
            texts(&mut editor)?
                .iter()
                .any(|entry| entry["text"] == "ein KLEINES wort")
        );
        editor.run("edit.undo", &json!({}))?;
    }
    Ok(())
}
