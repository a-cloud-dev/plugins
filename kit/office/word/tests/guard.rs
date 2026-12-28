use office_word::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), Box<dyn std::error::Error>>;

const GERMAN: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.docx");
const RESTRICT: &str = "review.restrict";
const CELLS: &str = "surface.deleteCells";

fn with_a_table() -> Result<Editor, Box<dyn std::error::Error>> {
    let mut editor = Editor::open("a.docx", GERMAN, None)?;
    editor.run("text.insert", &json!({ "text": "Davor" }))?;
    editor.run("text.newParagraph", &json!({}))?;
    editor.run("insert.table", &json!({ "rows": 4, "cols": 2 }))?;
    for text in ["Zucker", "2", "Mehl", "1", "Salz", "3"] {
        editor.run("text.insert", &json!({ "text": text }))?;
        editor.run("text.tab", &json!({}))?;
    }
    editor.run("caret.docEnd", &json!({}))?;
    editor.run("text.insert", &json!({ "text": "Offen" }))?;
    Ok(editor)
}

fn protect(editor: &mut Editor, exception: &Value, mode: &str) -> Outcome {
    editor.run("caret.docEnd", &json!({}))?;
    if exception == "whole" {
        editor.run("select.all", &json!({}))?;
    } else {
        editor.run("caret.wordLeft", &json!({ "extend": true }))?;
    }
    editor.run(RESTRICT, &json!({ "exception": "add" }))?;
    editor.run(RESTRICT, &json!({ "mode": mode }))?;
    editor.run("caret.docStart", &json!({}))?;
    editor.run("caret.down", &json!({}))?;
    Ok(())
}

fn tries() -> Vec<(&'static str, Value, usize)> {
    vec![
        (CELLS, json!({ "up": true }), 1),
        (CELLS, json!({ "up": false }), 1),
        ("table.merge", json!({}), 1),
        ("table.split", json!({ "rows": 2, "cols": 2 }), 1),
        ("table.insertRowBelow", json!({}), 1),
        ("table.insertColumnRight", json!({}), 1),
        ("table.deleteRow", json!({}), 1),
        ("table.deleteColumn", json!({}), 1),
        ("table.deleteTable", json!({}), 1),
        ("table.sort", json!({}), 1),
        ("edit.paste", json!({}), 1),
        ("edit.pasteText", json!({ "text": "fremd" }), 1),
        ("text.delete", json!({}), 1),
        ("surface.cover", json!({ "look": "line" }), 1),
        ("insert.pageNumber", json!({ "position": "bottom" }), 1),
    ]
}

#[test]
fn no_command_changes_a_table_outside_the_exception_of_a_protected_document() -> Outcome {
    let mut changed = Vec::new();
    for mode in ["readOnly", "comments", "forms"] {
        let mut all = tries();
        all.extend(
            tries()
                .into_iter()
                .take(2)
                .map(|(id, given, _)| (id, given, 3)),
        );
        for (id, given, down) in all {
            let mut editor = with_a_table()?;
            protect(&mut editor, &json!("word"), mode)?;
            editor.run("table.selectRow", &json!({}))?;
            editor.run("edit.copy", &json!({}))?;
            editor.run("select.collapse", &json!({}))?;
            for _ in 0..down {
                editor.run("caret.down", &json!({}))?;
            }
            editor.run("table.selectRow", &json!({}))?;
            let before = editor.save("a.docx")?;
            let answer = editor.run(id, &given);
            if answer.is_ok() || editor.save("a.docx")? != before {
                changed.push(format!("{mode} {id} {given} {down} {answer:?}"));
            }
            if let Err(reason) = answer {
                assert!(!reason.contains("nknown"), "{id}: {reason}");
            }
        }
    }
    assert!(changed.is_empty(), "{changed:#?}");
    Ok(())
}

#[test]
fn cells_are_deleted_where_everybody_may_edit() -> Outcome {
    let mut editor = with_a_table()?;
    protect(&mut editor, &json!("whole"), "readOnly")?;
    editor.run(CELLS, &json!({ "up": true }))?;
    let text = String::from_utf8(editor.save("a.txt")?)?;
    assert!(!text.contains("Zucker") && text.contains("Mehl"), "{text}");
    Ok(())
}

#[test]
fn cells_do_not_vanish_unseen_while_changes_have_to_be_tracked() -> Outcome {
    let mut editor = with_a_table()?;
    protect(&mut editor, &json!("word"), "trackedChanges")?;
    editor.run(CELLS, &json!({ "up": true }))?;
    editor.run(RESTRICT, &json!({ "stop": true }))?;
    editor.run("review.rejectAll", &json!({}))?;
    let text = String::from_utf8(editor.save("a.txt")?)?;
    assert!(text.contains("Zucker"), "{text}");
    let mut empty = Editor::open("a.docx", GERMAN, None)?;
    empty.run("insert.table", &json!({ "rows": 2, "cols": 2 }))?;
    empty.run(RESTRICT, &json!({ "mode": "trackedChanges" }))?;
    assert!(empty.run(CELLS, &json!({ "up": false })).is_err());
    Ok(())
}

#[test]
fn cells_beside_the_free_one_stay_where_they_are() -> Outcome {
    let mut editor = with_a_table()?;
    editor.run("caret.docStart", &json!({}))?;
    editor.run("caret.down", &json!({}))?;
    editor.run("caret.wordRight", &json!({ "extend": true }))?;
    editor.run(RESTRICT, &json!({ "exception": "add" }))?;
    editor.run(RESTRICT, &json!({ "mode": "readOnly" }))?;
    let before = editor.save("a.docx")?;
    assert!(editor.run(CELLS, &json!({ "up": true })).is_err());
    assert!(editor.save("a.docx")? == before);
    Ok(())
}

#[test]
fn the_pane_is_told_what_is_allowed_and_whether_a_password_guards_it() -> Outcome {
    let mut editor = with_a_table()?;
    editor.run("caret.wordLeft", &json!({ "extend": true }))?;
    editor.run(RESTRICT, &json!({ "exception": "add" }))?;
    editor.run(
        RESTRICT,
        &json!({ "mode": "readOnly", "password": "geheim" }),
    )?;
    let told = editor.run("surface.guard", &json!({}))?["value"].take();
    assert_eq!(told["protection"], "readOnly");
    assert_eq!(told["password"], true);
    assert_eq!(told["exceptions"], 1);
    let marks = told["marks"].as_array().map_or(0, Vec::len);
    assert_eq!(marks, 1, "{told}");
    Ok(())
}

#[test]
fn a_document_that_must_be_tracked_takes_no_cover() -> Outcome {
    let mut editor = with_a_table()?;
    editor.run(RESTRICT, &json!({ "mode": "trackedChanges" }))?;
    assert!(
        editor
            .run("surface.cover", &json!({ "look": "line" }))
            .is_err()
    );
    Ok(())
}
