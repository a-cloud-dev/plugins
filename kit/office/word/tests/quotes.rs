use office_word::Editor;
use serde_json::json;

const GERMAN: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.docx");
const ENGLISH: &[u8] = include_bytes!("../../../../plugins/office/templates/report-en.docx");

fn typed(file: &[u8], switched: bool) -> Result<String, String> {
    let mut editor = Editor::open("blank.docx", file, None)?;
    editor.run("tools.autocorrect", &json!({ "smartQuotes": switched }))?;
    for sign in ["\"", "Ja", "\"", " ", "'", "so", "'"] {
        editor.run("text.insert", &json!({ "text": sign }))?;
    }
    editor.run("select.paragraph", &json!({}))?;
    let copied = editor.copied();
    Ok(copied["text"]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_owned())
}

#[test]
fn quotes_follow_the_language_of_the_text() -> Result<(), String> {
    assert_eq!(typed(GERMAN, true)?, "„Ja“ ‚so‘");
    assert_eq!(
        typed(ENGLISH, true)?,
        "“Ja” ‘so’MONTHLY REPORT · NOVEMBER 2026"
    );
    assert_eq!(typed(GERMAN, false)?, "\"Ja\" 'so'");
    Ok(())
}

#[test]
fn an_address_at_the_start_of_a_line_keeps_its_small_letter() -> Result<(), String> {
    for (typed, kept) in [
        ("www.beispiel.de ", "www.beispiel.de"),
        ("ada@beispiel.de ", "ada@beispiel.de"),
        ("morgen ", "Morgen"),
    ] {
        let mut editor = Editor::open("blank.docx", GERMAN, None)?;
        for sign in typed.split_inclusive(['.', ' ', '@']) {
            let (word, last) = sign.split_at(sign.len() - 1);
            editor.run("text.insert", &json!({ "text": word }))?;
            editor.run("text.insert", &json!({ "text": last }))?;
        }
        editor.run("select.paragraph", &json!({}))?;
        let copied = editor.copied();
        assert_eq!(copied["text"].as_str().map(str::trim), Some(kept));
    }
    Ok(())
}
