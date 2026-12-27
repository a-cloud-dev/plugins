use office_word::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), String>;

const REPORT: &[u8] = include_bytes!("../../../../plugins/office/templates/report-de.docx");

fn author(editor: &mut Editor) -> Result<Value, String> {
    Ok(editor.run("file.properties", &json!({}))?["value"]["creator"].clone())
}

#[test]
fn what_the_inspection_removes_comes_back_with_undo() -> Outcome {
    let mut editor = Editor::open("report-de.docx", REPORT, None)?;
    editor.run("file.properties", &json!({ "author": "Ada Muster" }))?;
    assert_eq!(author(&mut editor)?, "Ada Muster");
    editor.run("file.inspect", &json!({ "remove": ["properties"] }))?;
    assert_eq!(author(&mut editor)?, "");
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(author(&mut editor)?, "Ada Muster");
    Ok(())
}
