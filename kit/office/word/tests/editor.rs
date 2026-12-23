use std::io::{Cursor, Read, Write};

use office_word::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), Box<dyn std::error::Error>>;

const REPORT: &[u8] = include_bytes!("../../../../plugins/office/templates/report-de.docx");
const RELATIONS: &str = "word/_rels/document.xml.rels";
const CUSTOM: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/customXml";
const UNKNOWN: &str = "customXml/item9.xml";

fn opened(bytes: &[u8]) -> Result<Editor, String> {
    Editor::open("report.docx", bytes, None)
}

fn text(editor: &mut Editor) -> Result<String, String> {
    editor.run("select.all", &json!({}))?;
    Ok(editor.copied()["text"]
        .as_str()
        .unwrap_or_default()
        .to_owned())
}

fn with_part(
    bytes: &[u8],
    name: &str,
    content: &[u8],
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    for index in 0..archive.len() {
        let mut part = archive.by_index(index)?;
        let title = part.name()?.into_owned();
        let mut held = Vec::new();
        part.read_to_end(&mut held)?;
        if title == RELATIONS {
            let relation = format!(
                "<Relationship Id=\"own9\" Type=\"{CUSTOM}\" Target=\"../{name}\"/></Relationships>"
            );
            held = String::from_utf8(held)?
                .replace("</Relationships>", &relation)
                .into_bytes();
        }
        writer.start_file(title, options)?;
        writer.write_all(&held)?;
    }
    writer.start_file(name, options)?;
    writer.write_all(content)?;
    Ok(writer.finish()?.into_inner())
}

#[test]
fn typed_text_is_there_after_saving_and_opening_again() -> Outcome {
    let mut editor = opened(REPORT)?;
    let before = text(&mut editor)?;
    editor.run("caret.docEnd", &json!({}))?;
    editor.run("text.insert", &json!({ "text": " Grüße" }))?;

    let mut again = opened(&editor.save("report.docx")?)?;

    assert_eq!(
        text(&mut again)?.trim_end(),
        format!("{} Grüße", before.trim_end())
    );
    Ok(())
}

#[test]
fn a_part_the_engine_does_not_know_survives_saving() -> Outcome {
    let file = with_part(REPORT, UNKNOWN, b"<own xmlns='urn:test'>kept</own>")?;
    let mut editor = opened(&file)?;
    editor.run("text.insert", &json!({ "text": "a" }))?;

    let saved = editor.save("report.docx")?;
    let mut content = String::new();
    zip::ZipArchive::new(Cursor::new(saved))?
        .by_name(UNKNOWN)?
        .read_to_string(&mut content)?;

    assert!(content.contains("kept"));
    Ok(())
}

#[test]
fn asking_for_the_state_paints_nothing_and_changes_nothing() -> Outcome {
    let mut editor = opened(REPORT)?;
    editor.run("insert.table", &json!({ "rows": 2, "cols": 2 }))?;
    editor.view();
    let revision = editor.view()["revision"].clone();

    for id in [
        "view.state",
        "layout.section",
        "table.properties",
        "format.state",
    ] {
        editor.run(id, &json!({}))?;
    }
    let view = editor.view();

    assert_eq!(view["changed"], json!([]));
    assert_eq!(view["revision"], revision);
    Ok(())
}

#[test]
fn one_letter_paints_one_band_of_one_page() -> Outcome {
    let mut editor = opened(REPORT)?;
    editor.view();
    editor.run("text.insert", &json!({ "text": "a" }))?;

    let view = editor.view();
    let changed = view["changed"].as_array().map_or(0, Vec::len);

    assert_eq!(changed, 1);
    assert_ne!(view["changed"][0][2], view["pages"][0][1]);
    Ok(())
}

#[test]
fn damaged_files_are_refused_with_a_reason() {
    for bytes in [&b""[..], b"PK\x03\x04 broken", &REPORT[..REPORT.len() / 2]] {
        assert!(opened(bytes).is_err_and(|reason| !reason.is_empty()));
    }
}

#[test]
fn what_needs_a_computer_is_refused() -> Outcome {
    let mut editor = opened(REPORT)?;

    assert!(
        editor
            .run("file.open", &json!({ "path": "/etc/hosts" }))
            .is_err()
    );
    assert_eq!(editor.view()["dirty"], Value::Bool(false));
    Ok(())
}

#[test]
fn a_double_press_takes_the_word_and_typing_replaces_only_that() -> Outcome {
    let mut editor = opened(REPORT)?;
    let before = text(&mut editor)?;
    editor.run("caret.docStart", &json!({}))?;
    editor.run("caret.down", &json!({}))?;
    let caret = editor.view()["caret"].clone();
    let press = json!({ "page": caret[0], "x": caret[1].as_f64().unwrap_or_default() + 4.0, "y": caret[2].as_f64().unwrap_or_default() + 6.0, "count": 2 });

    editor.run("surface.press", &press)?;
    editor.run("text.insert", &json!({ "text": "Kreis " }))?;

    assert_eq!(
        text(&mut editor)?,
        before.replacen("Arbeitsbereich ", "Kreis ", 1)
    );
    Ok(())
}

#[test]
fn a_press_leads_from_a_footnote_back_to_the_text() -> Outcome {
    let mut editor = opened(REPORT)?;
    editor.run("caret.docEnd", &json!({}))?;
    editor.run("references.footnote", &json!({}))?;
    editor.run("text.insert", &json!({ "text": "Quelle" }))?;
    assert_eq!(editor.view()["story"], "note");
    let note = editor.view()["caret"].clone();
    editor.run(
        "surface.press",
        &json!({ "page": 0, "x": 100.0, "y": 200.0, "count": 1 }),
    )?;
    assert_eq!(editor.view()["story"], "body");
    let press = json!({ "page": note[0], "x": note[1], "y": note[2].as_f64().unwrap_or_default() + 3.0, "count": 1 });
    editor.run("surface.press", &press)?;
    assert_eq!(editor.view()["story"], "note");
    Ok(())
}

#[test]
fn a_row_tells_the_height_it_is_drawn_with() -> Outcome {
    let mut editor = opened(REPORT)?;
    assert!(editor.status()["rowHeight"].is_null());
    editor.run("caret.docEnd", &json!({}))?;
    editor.run("insert.table", &json!({ "rows": 2, "cols": 2 }))?;
    editor.view();
    assert!(editor.status()["rowHeight"].as_f64().unwrap_or_default() > 10.0);
    Ok(())
}
