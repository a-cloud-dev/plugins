use office_word::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), Box<dyn std::error::Error>>;

const REPORT: &[u8] = include_bytes!("../../../../plugins/office/templates/report-de.docx");

fn letter() -> Result<Editor, String> {
    let mut editor = Editor::open("letter.docx", REPORT, None)?;
    editor.run("select.all", &json!({}))?;
    editor.run("text.insert", &json!({ "text": "Guten Tag " }))?;
    editor.run(
        "mailings.recipients",
        &json!({ "csv": "Vorname;Ort\nAda;Ulm\nBo;Bonn\nCleo;Ulm\n" }),
    )?;
    editor.run("mailings.insertField", &json!({ "field": "Vorname" }))?;
    Ok(editor)
}

fn text(name: &str, bytes: &[u8]) -> Result<String, String> {
    let mut editor = Editor::open(name, bytes, None)?;
    editor.run("select.all", &json!({}))?;
    Ok(editor.copied()["text"]
        .as_str()
        .unwrap_or_default()
        .to_owned())
}

#[test]
fn every_recipient_gets_a_letter_and_the_letter_itself_stays_open() -> Outcome {
    let mut editor = letter()?;
    let before = editor.save("letter.docx")?;

    let made = editor.made("mailings.finish", &json!({}), "letters.docx")?;

    let letters = text("letters.docx", &made)?;
    for name in ["Ada", "Bo", "Cleo"] {
        assert!(letters.contains(&format!("Guten Tag {name}")), "{letters}");
    }
    assert_eq!(
        text("letter.docx", &editor.save("letter.docx")?)?,
        text("letter.docx", &before)?
    );
    Ok(())
}

#[test]
fn a_filter_leaves_people_out_and_the_status_counts_them() -> Outcome {
    let mut editor = letter()?;
    editor.run(
        "mailings.filterRecipients",
        &json!({ "rules": [{ "field": "Ort", "op": "equal", "value": "Ulm" }] }),
    )?;

    let mail = editor.status()["mail"].clone();
    let made = editor.made("mailings.finish", &json!({}), "letters.docx")?;

    assert_eq!(mail["records"], 2);
    assert_eq!(mail["of"], 3);
    assert!(!text("letters.docx", &made)?.contains("Bo"));
    Ok(())
}

#[test]
fn only_commands_that_make_a_document_make_one() -> Outcome {
    let mut editor = letter()?;

    assert!(editor.made("format.bold", &json!({}), "x.docx").is_err());
    let labels = json!({ "product": "a4-3x7", "text": "Muster" });
    assert!(
        !editor
            .made("mailings.labels", &labels, "x.docx")?
            .is_empty()
    );
    let envelope = json!({ "size": "DL", "delivery": "Ada Muster\n89073 Ulm" });
    assert!(
        !editor
            .made("mailings.envelopes", &envelope, "x.docx")?
            .is_empty()
    );
    Ok(())
}

#[test]
fn labels_take_the_fields_as_the_list_names_them() -> Outcome {
    let mut editor = Editor::open("letter.docx", REPORT, None)?;
    let list = "Name;PLZ;Stadt\nAda Muster;89073;Ulm\nBo Muster;53111;Bonn\n";
    editor.run("mailings.recipients", &json!({ "csv": list }))?;
    let params = json!({
        "product": "a4-3x7",
        "fromRecipients": true,
        "address": { "LastName": ["Name"], "City": ["PLZ", "Stadt"] },
    });

    let labels = text(
        "x.docx",
        &editor.made("mailings.labels", &params, "x.docx")?,
    )?;

    assert!(labels.contains("Ada Muster"), "{labels}");
    assert!(labels.contains("53111 Bonn"), "{labels}");
    assert_eq!(
        editor.status()["mail"]["fields"],
        json!(["Name", "PLZ", "Stadt"])
    );
    Ok(())
}

#[test]
fn the_text_is_read_sentence_by_sentence() -> Outcome {
    let mut editor = Editor::open("letter.docx", REPORT, None)?;
    editor.run("select.all", &json!({}))?;
    editor.run(
        "text.insert",
        &json!({ "text": "Erster Satz. Zweiter Satz." }),
    )?;
    editor.run("caret.docStart", &json!({}))?;

    let read = editor.run("surface.sentences", &json!({}))?;

    let texts: Vec<&Value> = read["value"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|sentence| &sentence["text"])
        .collect();
    assert_eq!(texts, ["Erster Satz.", "Zweiter Satz."]);
    Ok(())
}
