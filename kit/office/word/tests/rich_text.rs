use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use office_word::Editor;
use serde_json::{Value, json};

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

#[test]
fn text_boxes_and_shapes_go_into_the_rich_text_with_their_words() -> Outcome {
    let mut editor = Editor::open("a.docx", REPORT, None)?;
    let star = json!({ "kind": "star", "fill": "FF8800" });
    editor.run("insert.shape", &star)?;
    editor.run("caret.docEnd", &json!({}))?;
    let words = json!({ "text": "Ein Kasten mit Text", "width": 200, "height": 60 });
    editor.run("insert.textBox", &words)?;
    let text = rich(&editor)?;
    assert!(!text.contains("7f3a"));
    assert_eq!(deep(&text), 0);
    assert_eq!(text.matches("\\shpinst").count(), 2);
    assert_eq!(text.matches("Ein Kasten mit Text").count(), 1);
    let (_, inside) = text.split_once("{\\shptxt ").ok_or("no words")?;
    assert!(inside.starts_with("\\pard"), "{inside}");
    assert!(text.contains("{\\sn shapeType}{\\sv 12}"));
    assert!(text.contains(&format!("{{\\sn fillColor}}{{\\sv {}}}", 0x00_88_FF)));
    assert!(text.contains("{\\footer"));
    Ok(())
}

#[test]
fn charts_groups_and_strokes_of_a_pen_go_into_the_rich_text_as_pictures() -> Outcome {
    let mut editor = Editor::open("a.txt", b"Before", None)?;
    editor.run("caret.docEnd", &json!({}))?;
    editor.run("insert.chart", &json!({ "type": "column" }))?;
    editor.run("caret.docEnd", &json!({}))?;
    let stroke = json!({ "page": 0, "points": [[100, 400], [160, 440], [220, 400]], "color": "C00000", "width": 3 });
    editor.run("draw.stroke", &stroke)?;
    let text = rich(&editor)?;
    assert_eq!(text.matches("\\pngblip").count(), 3);
    assert_eq!(text.matches("{\\sn pib}").count(), 1);
    assert_eq!(deep(&text), 0);
    assert!(text.contains("Before") && !text.contains("7f3a"));
    Ok(())
}

fn twentieths(points: f64) -> i64 {
    (points * 20.0).round() as i64
}

fn object(editor: &mut Editor, page: Value) -> Result<Value, String> {
    editor.run("surface.press", &page)?;
    Ok(editor.view()["object"].take())
}

#[test]
fn a_picture_beside_the_text_keeps_its_place_in_the_rich_text() -> Outcome {
    let mut editor = Editor::open("a.txt", b"Before", None)?;
    let data = STANDARD.encode(include_bytes!("four.png"));
    editor.run("insert.picture", &json!({ "data": data, "width": 120 }))?;
    editor.run("arrange.wrap", &json!({ "wrap": "square" }))?;
    let place = json!({ "page": 0, "x": 250, "y": 400 });
    editor.run("arrange.bounds", &place)?;
    let inside = json!({ "page": 0, "x": 300, "y": 440 });
    let before = object(&mut editor, inside.clone())?;
    assert_eq!(before["x"], 250.0);
    let text = rich(&editor)?;
    assert_eq!(deep(&text), 0);
    let left = twentieths(250.0 - 72.0);
    let top = twentieths(400.0 - 72.0);
    assert!(text.contains(&format!("\\shpleft{left}\\shptop{top}")));
    let again = Editor::open("a.rtf", text.as_bytes(), None)?;
    assert_eq!(rich(&again)?.matches("\\pngblip").count(), 1);
    Ok(())
}
