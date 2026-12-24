use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use office_word::Editor;
use serde_json::json;

type Outcome = Result<(), Box<dyn std::error::Error>>;

const REPORT: &[u8] = include_bytes!("../../../../plugins/office/templates/report-de.docx");
const PICTURE: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";

#[test]
fn a_picture_comes_with_the_markdown_and_is_there_when_it_is_opened() -> Outcome {
    let mut editor = Editor::open("report.docx", REPORT, None)?;
    editor.run(
        "insert.picture",
        &json!({ "data": PICTURE, "alt": "Punkt" }),
    )?;
    let text = String::from_utf8(editor.save("report.md")?)?;
    assert!(text.contains("![Punkt](data:image/png;base64,"), "{text}");
    let start = text.find("base64,").ok_or("no picture")? + 7;
    let end = start + text[start..].find(')').ok_or("no end")?;
    assert_eq!(
        STANDARD.decode(&text[start..end])?,
        STANDARD.decode(PICTURE)?
    );
    assert!(text.contains("Arbeitsbereich im Pilotbetrieb"));
    let again = Editor::open("report.md", text.as_bytes(), None)?;
    let saved = String::from_utf8(again.save("report.html")?)?;
    assert!(saved.contains("alt=\"Punkt\""), "{saved}");
    let kept = String::from_utf8(again.save("again.md")?)?;
    assert!(kept.contains("![Punkt](data:image/png;base64,"));
    Ok(())
}
