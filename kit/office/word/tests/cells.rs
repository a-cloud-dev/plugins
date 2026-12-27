use std::error::Error;

use office_word::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), Box<dyn Error>>;

const TABLE: &[u8] = b"| a | b | c |\n|---|---|---|\n| d | e | f |\n| g | h | i |\n";

fn table() -> Result<Editor, Box<dyn Error>> {
    Ok(Editor::open("table.md", TABLE, None)?)
}

fn run(editor: &mut Editor, id: &str, params: &Value) -> Outcome {
    editor.run(id, params)?;
    Ok(())
}

fn into(editor: &mut Editor, text: &str) -> Outcome {
    run(editor, "select.text", &json!({ "text": text }))
}

fn delete(editor: &mut Editor, up: bool) -> Outcome {
    run(editor, "surface.deleteCells", &json!({ "up": up }))
}

fn cells(editor: &mut Editor) -> Result<String, Box<dyn Error>> {
    let saved = String::from_utf8(editor.save("table.md")?)?;
    let rows = saved
        .lines()
        .filter(|line| line.starts_with('|') && !line.contains("--"));
    let shown = rows.map(|row| {
        let cells: Vec<&str> = row.trim_matches('|').split('|').map(str::trim).collect();
        cells.join(",")
    });
    Ok(shown.collect::<Vec<_>>().join("/"))
}

#[test]
fn a_deleted_cell_lets_those_below_move_up() -> Outcome {
    let mut editor = table()?;
    into(&mut editor, "b")?;
    delete(&mut editor, true)?;
    assert_eq!(cells(&mut editor)?, "a,e,c/d,h,f/g,,i");
    run(&mut editor, "text.insert", &json!({ "text": "x" }))?;
    assert_eq!(cells(&mut editor)?, "a,xe,c/d,h,f/g,,i");
    run(&mut editor, "edit.undo", &json!({}))?;
    run(&mut editor, "edit.undo", &json!({}))?;
    assert_eq!(cells(&mut editor)?, "a,b,c/d,e,f/g,h,i");
    Ok(())
}

#[test]
fn every_selected_cell_is_deleted_and_not_only_one() -> Outcome {
    let mut editor = table()?;
    into(&mut editor, "a")?;
    for _ in 0..2 {
        run(&mut editor, "caret.right", &json!({ "extend": true }))?;
    }
    delete(&mut editor, true)?;
    assert_eq!(cells(&mut editor)?, "d,e,c/g,h,f/,,i");
    run(&mut editor, "edit.undo", &json!({}))?;
    delete(&mut editor, false)?;
    assert!(
        cells(&mut editor)?.starts_with("c,"),
        "{}",
        cells(&mut editor)?
    );
    Ok(())
}

#[test]
fn a_row_whose_cells_all_go_is_gone() -> Outcome {
    let mut editor = table()?;
    into(&mut editor, "e")?;
    run(&mut editor, "table.selectRow", &json!({}))?;
    delete(&mut editor, false)?;
    assert_eq!(cells(&mut editor)?, "a,b,c/g,h,i");
    Ok(())
}

#[test]
fn an_empty_cell_and_the_last_one_are_deleted_too() -> Outcome {
    let mut editor = table()?;
    into(&mut editor, "h")?;
    delete(&mut editor, true)?;
    assert_eq!(cells(&mut editor)?, "a,b,c/d,e,f/g,,i");
    delete(&mut editor, false)?;
    assert!(cells(&mut editor)?.contains("g,i"));
    Ok(())
}

#[test]
fn merged_cells_below_say_why_nothing_moves() -> Outcome {
    let mut editor = table()?;
    into(&mut editor, "g")?;
    for _ in 0..2 {
        run(&mut editor, "caret.right", &json!({ "extend": true }))?;
    }
    run(&mut editor, "table.merge", &json!({}))?;
    into(&mut editor, "b")?;
    let before = cells(&mut editor)?;
    let refused = editor.run("surface.deleteCells", &json!({ "up": true }));
    assert_eq!(refused, Err("Merged cells are in the way".into()));
    assert_eq!(cells(&mut editor)?, before);
    Ok(())
}

#[test]
fn with_tracked_changes_the_cells_stay_until_someone_agrees() -> Outcome {
    let mut editor = table()?;
    run(&mut editor, "review.trackChanges", &json!({ "on": true }))?;
    into(&mut editor, "b")?;
    delete(&mut editor, true)?;
    let saved = editor.save("table.docx")?;
    let mut again = Editor::open("table.docx", &saved, None)?;
    run(&mut again, "review.rejectAll", &json!({}))?;
    assert_eq!(cells(&mut again)?, "a,b,c/d,e,f/g,h,i");
    Ok(())
}

#[test]
fn outside_a_table_there_is_nothing_to_delete() -> Outcome {
    let mut editor = Editor::open("new.txt", b"word", None)?;
    assert!(delete(&mut editor, true).is_err());
    Ok(())
}
