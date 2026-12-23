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
