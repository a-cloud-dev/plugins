use office_word::Editor;
use serde_json::json;

type Outcome = Result<(), Box<dyn std::error::Error>>;

const SECTIONS: &[u8] = include_bytes!("../../samples/word/hdr-header-footer.docx");
const REPORT: &[u8] = include_bytes!("../../../../plugins/office/templates/report-de.docx");

fn rich(editor: &Editor) -> Result<String, Box<dyn std::error::Error>> {
    Ok(String::from_utf8(editor.save("a.rtf")?)?)
}

fn deep(text: &str) -> i64 {
    text.replace("\\{", "")
        .replace("\\}", "")
        .chars()
        .fold(0, |deep, one| match one {
            '{' => deep + 1,
            '}' => deep - 1,
            _ => deep,
        })
}

#[test]
fn a_footer_with_page_numbers_goes_into_the_rich_text() -> Outcome {
    let mut editor = Editor::open("a.docx", REPORT, None)?;
    editor.run(
        "insert.pageNumber",
        &json!({ "position": "bottom", "align": "center", "format": "x of y" }),
    )?;
    let text = rich(&editor)?;
    let footer = text.split("{\\footer").nth(1).ok_or("no footer")?;
    assert!(footer.contains("{\\field{\\*\\fldinst PAGE}"), "{footer}");
    assert!(!text.contains("7f3a"));
    assert_eq!(deep(&text), 0);
    let again = Editor::open("a.rtf", text.as_bytes(), None)?;
    assert!(rich(&again)?.contains("\\fldinst PAGE"));
    Ok(())
}

#[test]
fn every_header_and_footer_comes_back_in_its_section() -> Outcome {
    let text = rich(&Editor::open("a.docx", SECTIONS, None)?)?;
    assert!(!text.contains("7f3a"));
    assert_eq!(deep(&text), 0);
    let again = rich(&Editor::open("a.rtf", text.as_bytes(), None)?)?;
    let count = |text: &str| text.matches("{\\header").count() + text.matches("{\\footer").count();
    assert!(count(&text) > 0);
    assert_eq!(count(&text), count(&again));
    Ok(())
}
