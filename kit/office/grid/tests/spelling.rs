use std::io::Read;

use office_grid::Editor;
use serde_json::{Value, json};

type Tried = Result<(), Box<dyn std::error::Error>>;

const SPANISH: &[u8] =
    include_bytes!("../../../../plugins/office/surface/assets/words/spanish.dat");
const LIST: &[u8] = include_bytes!("../../../../plugins/office/surface/assets/words/german.dat");

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");

fn filled(cells: &[(&str, &str)]) -> Result<Editor, Box<dyn std::error::Error>> {
    let mut list = Vec::new();
    flate2::read::GzDecoder::new(LIST).read_to_end(&mut list)?;
    let mut editor = Editor::open("blank-de.xlsx", BLANK, None)?;
    editor.speak("de");
    editor.teach("german", &list)?;
    for (cell, text) in cells {
        editor.run("edit.goTo", &json!({ "reference": cell }))?;
        editor.run("surface.enter", &json!({ "text": text, "then": "stay" }))?;
    }
    Ok(editor)
}

fn slips(editor: &mut Editor) -> Result<Vec<Value>, String> {
    let answer = editor.ask("spell.slips", &json!({}))?;
    Ok(answer["value"].as_array().cloned().unwrap_or_default())
}

#[test]
fn slips_are_named_with_their_cell_and_mended_everywhere() -> Tried {
    let cells = [
        ("A1", "Rechnug März"),
        ("A2", "Rechnug März"),
        ("B1", "Miete"),
        ("B2", "12"),
    ];
    let mut editor = filled(&cells)?;
    let mut found = slips(&mut editor)?;
    assert_eq!(found.len(), 1);
    let mut slip = found.pop().ok_or("no slip")?;
    assert_eq!(
        (&slip["word"], &slip["cell"], &slip["times"]),
        (&json!("Rechnug"), &json!("A1"), &json!(2))
    );
    let params = json!({ "word": slip["word"], "lang": slip["lang"] });
    let guesses = editor.ask("spell.guesses", &params)?;
    assert_eq!(guesses["value"][0], "Rechnung");
    slip["to"] = json!("Rechnung März");
    editor.run("surface.mend", &slip)?;
    assert_eq!(slips(&mut editor)?, Vec::<Value>::new());
    Ok(())
}

#[test]
fn ignored_and_learned_words_are_right_and_an_english_person_is_checked_in_english() -> Tried {
    let mut editor = filled(&[("A1", "Blorix"), ("A2", "Zimdal")])?;
    editor.run("spell.ignore", &json!({ "word": "Blorix" }))?;
    editor.run("spell.learn", &json!({ "words": ["Zimdal"] }))?;
    assert_eq!(slips(&mut editor)?, Vec::<Value>::new());
    let texts = editor.ask("surface.texts", &json!({}))?;
    assert_eq!(texts["value"], json!([]));
    editor.speak("en");
    assert!(editor.wanted().is_empty());
    editor.run("edit.goTo", &json!({ "reference": "A1" }))?;
    editor.run(
        "surface.enter",
        &json!({ "text": "Open reciepts", "then": "stay" }),
    )?;
    let found = slips(&mut editor)?;
    assert_eq!((&found[0]["word"], found.len()), (&json!("reciepts"), 1));
    Ok(())
}

#[test]
fn a_sheet_is_checked_in_the_language_that_is_chosen() -> Tried {
    let mut editor = Editor::open("liste.xlsx", BLANK, None)?;
    editor.speak("de");
    editor.run(
        "surface.enter",
        &json!({ "text": "exelente", "then": "stay" }),
    )?;
    editor.run("spell.speak", &json!({ "lang": "es-ES" }))?;
    assert_eq!(editor.wanted(), ["spanish"]);
    let mut list = Vec::new();
    flate2::read::GzDecoder::new(SPANISH).read_to_end(&mut list)?;
    editor.teach("spanish", &list)?;
    let slips = editor.run("spell.slips", &json!({}))?["value"].take();
    assert_eq!(
        [&slips[0]["word"], &slips[0]["lang"]],
        ["exelente", "es-ES"]
    );
    Ok(())
}

#[test]
fn a_header_and_a_footer_are_checked_without_their_codes() -> Tried {
    let mut editor = filled(&[("A1", "Miete")])?;
    let header = "&L&\"Calibri,Bold\"&12Rechnug&C&KFF0000Seite &P von &N&R&A&&D";
    let params = json!({ "header": header, "firstHeader": "Vieleicht" });
    editor.run("pageLayout.headerFooter", &params)?;
    let mut found = slips(&mut editor)?;
    assert_eq!(found.len(), 1);
    let mut slip = found.pop().ok_or("no slip")?;
    assert_eq!(
        (&slip["word"], &slip["edge"]),
        (&json!("Rechnug"), &json!("header"))
    );
    assert_eq!(slip["start"], json!(header.find("Rechnug")));
    let mended = header.replace("Rechnug", "Rechnung");
    slip["to"] = json!(mended);
    editor.run("surface.mend", &slip)?;
    let held = editor.ask("pageLayout.headerFooter", &json!({}))?;
    assert_eq!(held["value"]["header"], json!(mended));
    assert!(slips(&mut editor)?.is_empty());
    let own_first = json!({ "differentFirst": true });
    editor.run("pageLayout.headerFooter", &own_first)?;
    assert_eq!(slips(&mut editor)?.len(), 1);
    Ok(())
}
