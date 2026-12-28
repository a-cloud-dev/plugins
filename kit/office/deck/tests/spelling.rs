use std::io::Read;

use office_deck::Editor;
use serde_json::{Value, json};

type Tried = Result<(), Box<dyn std::error::Error>>;

const LIST: &[u8] = include_bytes!("../../../../plugins/office/surface/assets/words/german.dat");

const PITCH: &[u8] = include_bytes!("../../../../plugins/office/templates/pitch-de.pptx");

fn taught() -> Result<Editor, Box<dyn std::error::Error>> {
    let mut list = Vec::new();
    flate2::read::GzDecoder::new(LIST).read_to_end(&mut list)?;
    let mut editor = Editor::open("pitch.pptx", PITCH, None)?;
    editor.speak("de");
    assert_eq!(editor.wanted(), ["german"]);
    editor.teach("german", &list)?;
    Ok(editor)
}

fn list(editor: &mut Editor, id: &str) -> Result<Vec<Value>, String> {
    let answer = editor.run(id, &json!({}))?;
    Ok(answer["value"].as_array().cloned().unwrap_or_default())
}

#[test]
fn the_template_is_free_of_slips_and_a_slip_gets_a_wave() -> Tried {
    let mut editor = taught()?;
    assert!(editor.wanted().is_empty());
    assert_eq!(list(&mut editor, "spell.slips")?, Vec::<Value>::new());
    assert_eq!(list(&mut editor, "office.texts")?, Vec::<Value>::new());
    editor.run("insert.textBox", &json!({ "text": "Größere Umsaetze" }))?;
    let slips = list(&mut editor, "spell.slips")?;
    assert_eq!(slips.len(), 1);
    assert_eq!(
        (&slips[0]["word"], &slips[0]["start"]),
        (&json!("Umsaetze"), &json!(8))
    );
    assert_eq!(list(&mut editor, "spell.waves")?.len(), 1);
    Ok(())
}

#[test]
fn a_slip_in_a_table_is_mended_and_found_at_the_caret() -> Tried {
    let mut editor = taught()?;
    let data = json!({ "rows": 1, "cols": 2, "data": [["Jahr", "Umsatzz"]] });
    editor.run("insert.table", &data)?;
    let mut slip = list(&mut editor, "spell.slips")?.pop().ok_or("no slip")?;
    let cell = json!([slip["row"], slip["col"]]);
    editor.run(
        "text.edit",
        &json!({ "id": slip["shape"], "cell": cell, "at": [0, 3] }),
    )?;
    let near = editor.run("spell.near", &json!({}))?;
    assert_eq!(near["value"]["suggestions"][0], "Umsatz");
    let waves = list(&mut editor, "spell.waves")?;
    let near = |at: &Value| json!({ "at": [at[0].as_f64().map(|x| x + 2.0), at[1].as_f64().map(|y| y + 2.0)] });
    let on = editor.run("spell.near", &near(&waves[0][0]))?;
    assert_eq!(on["value"]["word"], "Umsatzz");
    let off = editor.run("spell.near", &json!({ "at": [1, 1] }))?;
    assert_eq!(off["value"], Value::Null);
    slip["to"] = json!("Umsatz");
    editor.run("review.spellingChange", &slip)?;
    assert_eq!(list(&mut editor, "spell.slips")?, Vec::<Value>::new());
    Ok(())
}

#[test]
fn text_without_a_language_speaks_that_of_the_rest() -> Tried {
    let english = include_bytes!("../../../../plugins/office/templates/pitch-en.pptx");
    let mut editor = Editor::open("pitch.pptx", english, None)?;
    editor.speak("de");
    assert_eq!(list(&mut editor, "spell.slips")?, Vec::<Value>::new());
    editor.run("insert.textBox", &json!({ "text": "Some wrods" }))?;
    assert!(editor.wanted().is_empty());
    let slips = list(&mut editor, "spell.slips")?;
    assert_eq!(
        (&slips[0]["word"], &slips[0]["lang"]),
        (&json!("wrods"), &json!("en-US"))
    );
    Ok(())
}

#[test]
fn the_word_being_typed_gets_no_wave_and_a_known_word_none_at_all() -> Tried {
    let mut editor = taught()?;
    let made = editor.run("insert.textBox", &json!({ "text": "Der " }))?;
    let id = &made["value"]["id"];
    editor.run("text.edit", &json!({ "id": id, "at": [0, 4] }))?;
    editor.run("office.type", &json!({ "text": "Blorix" }))?;
    assert_eq!(list(&mut editor, "spell.waves")?, Vec::<Value>::new());
    editor.run("office.type", &json!({ "text": " " }))?;
    assert_eq!(list(&mut editor, "spell.waves")?.len(), 1);
    editor.run("spell.learn", &json!({ "words": ["Blorix"] }))?;
    assert_eq!(list(&mut editor, "spell.waves")?, Vec::<Value>::new());
    Ok(())
}

#[test]
fn a_whole_presentation_turns_to_polish() -> Tried {
    let mut editor = taught()?;
    editor.run("format.languageAll", &json!({ "lang": "pl-PL" }))?;
    assert_eq!(editor.wanted(), ["polish"]);
    Ok(())
}
