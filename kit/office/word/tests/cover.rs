use std::io::{Cursor, Read};

use office_word::Editor;
use serde_json::json;
use zip::ZipArchive;

type Outcome = Result<(), Box<dyn std::error::Error>>;

const GERMAN: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.docx");
const REPORT: &[u8] = include_bytes!("../../../../plugins/office/templates/report-de.docx");
const COVER: &str = "surface.cover";
const LOOKS: [&str; 5] = ["line", "centred", "filled", "edge", "large"];

fn text(editor: &Editor) -> Result<String, Box<dyn std::error::Error>> {
    Ok(String::from_utf8(editor.save("a.txt")?)?)
}

fn pages(editor: &mut Editor) -> usize {
    let view = editor.view();
    view["pages"].as_array().map_or(0, Vec::len)
}

#[test]
fn a_title_is_typed_on_the_cover_and_kept_when_another_look_is_chosen() -> Outcome {
    let mut editor = Editor::open("a.docx", REPORT, None)?;
    let before = pages(&mut editor);
    editor.run(COVER, &json!({ "look": "line" }))?;
    editor.run("text.insert", &json!({ "text": "Der Hafen" }))?;
    for look in LOOKS {
        editor.run(COVER, &json!({ "look": look }))?;
        let text = text(&editor)?;
        assert_eq!(text.matches("Der Hafen").count(), 1, "{look}: {text}");
        assert_eq!(text.matches("[Untertitel]").count(), 1, "{look}: {text}");
        assert_eq!(pages(&mut editor), before + 1, "{look}");
    }
    Ok(())
}

#[test]
fn a_cover_is_one_step_back_and_is_still_a_cover_in_the_saved_file() -> Outcome {
    let mut editor = Editor::open("a.docx", GERMAN, None)?;
    editor.run("text.insert", &json!({ "text": "Erster Satz" }))?;
    let before = text(&editor)?;
    editor.run(COVER, &json!({ "look": "filled" }))?;
    let saved = editor.save("a.docx")?;
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(text(&editor)?, before);
    let mut again = Editor::open("a.docx", &saved, None)?;
    assert_eq!(again.status()["cover"], true);
    again.run(COVER, &json!({ "remove": true }))?;
    assert_eq!(text(&again)?.trim(), "Erster Satz");
    assert_eq!(again.status()["cover"], false);
    assert!(again.run(COVER, &json!({ "remove": true })).is_err());
    Ok(())
}

#[test]
fn a_german_cover_names_the_month_in_german() -> Outcome {
    let mut editor = Editor::open("a.docx", GERMAN, None)?;
    editor.run(COVER, &json!({ "look": "line" }))?;
    let text = text(&editor)?;
    let date = text
        .lines()
        .find(|line| line.contains("20"))
        .unwrap_or_default();
    assert!(!date.contains(','), "{date}");
    assert!(date.contains(". "), "{date}");
    Ok(())
}

fn has_first_page(editor: &Editor) -> Result<bool, Box<dyn std::error::Error>> {
    let mut found = ZipArchive::new(Cursor::new(editor.save("a.docx")?))?;
    let mut xml = String::new();
    found
        .by_name("word/document.xml")?
        .read_to_string(&mut xml)?;
    let section = xml.rsplit("<w:sectPr").next().unwrap_or_default();
    Ok(section.contains("<w:titlePg/>"))
}

#[test]
fn what_stands_on_every_page_does_not_stand_on_the_cover() -> Outcome {
    let mut editor = Editor::open("a.docx", REPORT, None)?;
    assert!(!has_first_page(&editor)?);
    editor.run(COVER, &json!({ "look": "line" }))?;
    assert!(has_first_page(&editor)?);
    let mut again = Editor::open("a.docx", &editor.save("a.docx")?, None)?;
    again.run(COVER, &json!({ "look": "edge" }))?;
    again.run(COVER, &json!({ "remove": true }))?;
    assert!(!has_first_page(&again)?);
    Ok(())
}

#[test]
fn a_first_page_of_its_own_outlives_the_cover() -> Outcome {
    let mut editor = Editor::open("a.docx", REPORT, None)?;
    editor.run("layout.differentFirstPage", &json!({ "value": true }))?;
    editor.run(COVER, &json!({ "look": "line" }))?;
    editor.run(COVER, &json!({ "remove": true }))?;
    assert!(has_first_page(&editor)?);
    Ok(())
}

#[test]
fn a_head_written_on_the_cover_is_not_hidden_when_the_cover_goes() -> Outcome {
    let mut editor = Editor::open("a.docx", REPORT, None)?;
    editor.run(COVER, &json!({ "look": "line" }))?;
    editor.run("insert.editHeader", &json!({}))?;
    editor.run("text.insert", &json!({ "text": "Entwurf" }))?;
    editor.run("insert.closeHeader", &json!({}))?;
    editor.run(COVER, &json!({ "remove": true }))?;
    assert!(has_first_page(&editor)?);
    Ok(())
}

#[test]
fn a_cover_has_the_colour_of_the_headings_of_our_templates() -> Outcome {
    let editor = Editor::open("a.docx", REPORT, None)?;
    let accent = editor.status()["accent"].to_string().to_uppercase();
    assert!(accent.contains("5E6AD2"), "{accent}");
    Ok(())
}
