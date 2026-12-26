use office_word::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), String>;

const REPORT: &[u8] = include_bytes!("../../../../plugins/office/templates/report-de.docx");

fn style(editor: &mut Editor, name: &str) -> Result<Value, String> {
    let list = editor.run("surface.styles", &json!({}))?["value"].take();
    let found = list
        .as_array()
        .and_then(|list| list.iter().find(|style| style["name"] == name).cloned());
    found.ok_or_else(|| format!("no style {name}"))
}

#[test]
fn a_changed_style_keeps_its_new_look_in_the_file() -> Outcome {
    let mut editor = Editor::open("report-de.docx", REPORT, None)?;
    let change = json!({
        "style": "Heading 1",
        "chr": { "size": 31.0, "color": "#0A7A3C", "bold": false, "underline": "single" },
        "para": { "align": "center", "spaceBefore": 20.0, "lineSpacing": { "rule": "multiple", "value": 1.5 } },
    });
    editor.run("styles.modify", &change)?;
    let mut again = Editor::open("again.docx", &editor.save("again.docx")?, None)?;
    let found = style(&mut again, "Heading 1")?;
    assert_eq!(found["look"]["size"], 31.0);
    assert_eq!(found["look"]["color"], "#0A7A3C");
    assert_eq!(found["look"]["bold"], false);
    assert_eq!(found["look"]["underline"], "single");
    assert_eq!(found["lines"]["align"], "center");
    assert_eq!(found["lines"]["before"], 20.0);
    assert_eq!(found["lines"]["lineSpacing"]["value"], 1.5);
    Ok(())
}

#[test]
fn a_style_of_ones_own_can_be_renamed_and_deleted() -> Outcome {
    let mut editor = Editor::open("report-de.docx", REPORT, None)?;
    editor.run("styles.create", &json!({ "name": "Hinweis" }))?;
    assert_eq!(style(&mut editor, "Hinweis")?["builtin"], false);
    editor.run(
        "styles.modify",
        &json!({ "style": "Hinweis", "name": "Merksatz" }),
    )?;
    assert_eq!(style(&mut editor, "Merksatz")?["quick"], true);
    editor.run("styles.delete", &json!({ "style": "Merksatz" }))?;
    assert!(style(&mut editor, "Merksatz").is_err());
    editor.run("edit.undo", &json!({}))?;
    assert!(style(&mut editor, "Merksatz").is_ok());
    Ok(())
}
