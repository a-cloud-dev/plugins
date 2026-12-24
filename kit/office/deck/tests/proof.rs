use office_deck::Editor;
use serde_json::{Value, json};

const PITCH: &[u8] = include_bytes!("../../../../plugins/office/templates/pitch-de.pptx");

fn texts(editor: &mut Editor) -> Result<Vec<Value>, String> {
    let texts = editor.run("office.texts", &json!({}))?;
    Ok(texts["value"].as_array().cloned().unwrap_or_default())
}

#[test]
fn every_text_of_the_slides_is_named_and_one_word_of_it_mended() -> Result<(), String> {
    let mut editor = Editor::open("pitch.pptx", PITCH)?;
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
