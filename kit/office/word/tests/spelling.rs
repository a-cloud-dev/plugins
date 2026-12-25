use std::io::Read;

use office_word::Editor;
use serde_json::{Value, json};

type Tried = Result<(), Box<dyn std::error::Error>>;
type Opened = Result<Editor, Box<dyn std::error::Error>>;

const LIST: &[u8] = include_bytes!("../../../../plugins/office/surface/assets/words/german.dat");
const FRENCH: &[u8] = include_bytes!("../../../../plugins/office/surface/assets/words/french.dat");
const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.docx");

fn untaught(text: &str) -> Opened {
    let mut editor = Editor::open("brief.docx", BLANK, None)?;
    for (number, line) in text.split('\n').enumerate() {
        if number > 0 {
            editor.run("text.insert", &json!({ "text": "\n" }))?;
        }
        editor.run("text.insert", &json!({ "text": line }))?;
    }
    Ok(editor)
}

fn written(text: &str) -> Opened {
    let mut list = Vec::new();
    flate2::read::GzDecoder::new(LIST).read_to_end(&mut list)?;
    let mut editor = untaught(text)?;
    editor.teach("german", &list)?;
    editor.run("caret.docStart", &json!({}))?;
    Ok(editor)
}

fn waves(editor: &mut Editor) -> Result<usize, String> {
    let answer = editor.run("spell.waves", &json!({ "first": 0, "last": 9 }))?;
    Ok(answer["value"].as_array().map_or(0, Vec::len))
}

fn ask(editor: &mut Editor, id: &str, params: &Value) -> Result<Value, String> {
    Ok(editor.run(id, params)?["value"].clone())
}

#[test]
fn german_text_asks_for_the_list_and_gets_its_waves() -> Tried {
    let mut editor = untaught("Die Addresse ist richtig, die Rechnug nicht.")?;
    assert_eq!(editor.wanted(), ["german"]);
    assert_eq!(waves(&mut editor)?, 0);
    let mut editor = written("Die Addresse ist richtig, die Rechnug nicht.")?;
    assert_eq!(waves(&mut editor)?, 2);
    Ok(())
}

#[test]
fn the_word_being_typed_gets_no_wave_until_it_is_left() -> Tried {
    let mut editor = written("Hallo ")?;
    editor.run("caret.docEnd", &json!({}))?;
    editor.run("text.insert", &json!({ "text": "Rechnug" }))?;
    ask(&mut editor, "format.state", &json!({}))?;
    assert_eq!(waves(&mut editor)?, 0);
    editor.run("text.insert", &json!({ "text": " " }))?;
    assert_eq!(waves(&mut editor)?, 1);
    Ok(())
}

#[test]
fn a_better_word_replaces_the_slip_and_can_be_undone() -> Tried {
    let mut editor = written("Unsere Addresse bleibt.")?;
    let found = ask(&mut editor, "review.spelling", &json!({}))?;
    assert_eq!(found["text"], "Addresse");
    assert_eq!(found["suggestions"][0], "Adresse");
    editor.run("review.applySuggestion", &json!({ "text": "Adresse" }))?;
    assert_eq!(waves(&mut editor)?, 0);
    let done = ask(&mut editor, "review.spelling", &json!({}))?;
    assert_eq!(done["done"], true);
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(waves(&mut editor)?, 1);
    Ok(())
}

#[test]
fn the_check_walks_from_slip_to_slip() -> Tried {
    let mut editor = written("Ein Feler hier.\nNoch ein Fehlre dort.")?;
    let mut met = Vec::new();
    for _ in 0..3 {
        let found = ask(&mut editor, "review.spelling", &json!({}))?;
        met.push(found["text"].as_str().unwrap_or_default().to_owned());
        editor.run("caret.right", &json!({}))?;
    }
    assert_eq!(met, ["Feler", "Fehlre", "Feler"]);
    Ok(())
}

#[test]
fn ignored_added_and_known_words_lose_their_wave() -> Tried {
    let mut editor = written("Quarkus Blorix Zimdal")?;
    assert_eq!(waves(&mut editor)?, 3);
    editor.run("review.ignoreAll", &json!({ "word": "Quarkus" }))?;
    editor.run("spell.learn", &json!({ "words": ["Blorix", "Zimdal"] }))?;
    assert_eq!(waves(&mut editor)?, 0);
    editor.run("spell.learn", &json!({ "words": ["Zimdal"] }))?;
    assert_eq!(waves(&mut editor)?, 1);
    Ok(())
}

#[test]
fn text_of_another_language_is_left_to_its_own_check() -> Tried {
    let mut editor = written("Der Text ist gut.")?;
    editor.run("select.all", &json!({}))?;
    editor.run("review.language", &json!({ "lang": "en-US" }))?;
    editor.run("text.insert", &json!({ "text": "Thsi is wrong" }))?;
    let found = ask(&mut editor, "review.spelling", &json!({}))?;
    assert_eq!(found["text"], "Thsi");
    assert_eq!(waves(&mut editor)?, 0);
    Ok(())
}

#[test]
fn headers_and_footnotes_get_waves_too() -> Tried {
    let mut editor = written("Ein Haus.")?;
    editor.run("references.footnote", &json!({}))?;
    editor.run("text.insert", &json!({ "text": "Eine Fussnohte hier" }))?;
    assert_eq!(waves(&mut editor)?, 1);
    editor.run("insert.editHeader", &json!({}))?;
    editor.run("text.insert", &json!({ "text": "Unser Brifkopf hier" }))?;
    assert_eq!(waves(&mut editor)?, 2);
    Ok(())
}

#[test]
fn french_in_a_german_letter_is_checked_in_french() -> Tried {
    let mut editor = written("Guten Tag. ")?;
    editor.run("caret.docEnd", &json!({}))?;
    editor.run("review.language", &json!({ "lang": "fr-FR" }))?;
    editor.run(
        "text.insert",
        &json!({ "text": "Bonjour, voici le developpement" }),
    )?;
    assert_eq!(editor.wanted(), ["french"]);
    let mut list = Vec::new();
    flate2::read::GzDecoder::new(FRENCH).read_to_end(&mut list)?;
    editor.teach("french", &list)?;
    assert!(editor.wanted().is_empty());
    editor.run("caret.docStart", &json!({}))?;
    assert_eq!(waves(&mut editor)?, 1);
    let found = ask(&mut editor, "review.spelling", &json!({}))?;
    assert_eq!(found["text"], "developpement");
    assert_eq!(found["suggestions"][0], "développement");
    Ok(())
}
