use std::error::Error;

use office_word::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), Box<dyn Error>>;

fn with_table(rows: u32, cols: u32) -> Result<Editor, Box<dyn Error>> {
    let mut editor = Editor::open("new.txt", b"", None)?;
    editor.run("insert.table", &json!({ "rows": rows, "cols": cols }))?;
    Ok(editor)
}

fn tables(editor: &mut Editor, page: u32) -> Result<Value, Box<dyn Error>> {
    Ok(editor.run("surface.tables", &json!({ "page": page }))?["value"].take())
}

fn grip(tables: &Value, kind: &str, line: u32) -> Result<[f64; 2], Box<dyn Error>> {
    let grips = tables["grips"].as_array().ok_or("no grips")?;
    let found = grips
        .iter()
        .find(|grip| grip[4] == kind && grip[5] == line)
        .ok_or(format!("no {kind} {line}"))?;
    let side = |at: usize| found[at].as_f64().unwrap_or_default();
    Ok([side(0) + side(2) / 2.0, side(1) + side(3) / 2.0])
}

fn widths(tables: &Value) -> Vec<f64> {
    let lines: Vec<f64> = tables["tables"][0]["cols"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_f64)
        .collect();
    lines.windows(2).map(|pair| pair[1] - pair[0]).collect()
}

#[test]
fn a_page_tells_the_lines_of_its_tables_and_a_line_moves_where_it_is_dropped() -> Outcome {
    let mut editor = with_table(2, 3)?;
    let before = tables(&mut editor, 0)?;
    assert_eq!(
        before["tables"][0]["rows"].as_array().map(Vec::len),
        Some(2)
    );
    let [x, y] = grip(&before, "column", 1)?;
    editor.run(
        "table.resizeDrag",
        &json!({ "page": 0, "x": x, "y": y, "toX": x + 30.0, "toY": y }),
    )?;
    let after = tables(&mut editor, 0)?;
    assert!((widths(&after)[0] - widths(&before)[0] - 30.0).abs() < 0.5);
    assert!((widths(&after).iter().sum::<f64>() - widths(&before).iter().sum::<f64>()).abs() < 0.5);
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(widths(&tables(&mut editor, 0)?), widths(&before));
    Ok(())
}

#[test]
fn the_plus_between_two_rows_or_columns_adds_one_there() -> Outcome {
    let mut editor = with_table(2, 3)?;
    let held = tables(&mut editor, 0)?;
    let [x, y] = grip(&held, "addRow", 1)?;
    editor.run("table.insertAt", &json!({ "page": 0, "x": x, "y": y }))?;
    let held = tables(&mut editor, 0)?;
    let [x, y] = grip(&held, "addColumn", 2)?;
    editor.run("table.insertAt", &json!({ "page": 0, "x": x, "y": y }))?;
    let held = tables(&mut editor, 0)?;
    assert_eq!(held["tables"][0]["rows"].as_array().map(Vec::len), Some(3));
    assert_eq!(widths(&held).len(), 4);
    Ok(())
}

#[test]
fn a_page_without_a_table_and_a_page_that_is_not_there_have_no_lines() -> Outcome {
    let mut editor = Editor::open("new.txt", b"Hafen", None)?;
    for page in [0, 7] {
        assert_eq!(
            tables(&mut editor, page)?,
            json!({ "tables": [], "grips": [] })
        );
    }
    Ok(())
}

fn choose(editor: &mut Editor, kind: &str, line: u32) -> Result<usize, Box<dyn Error>> {
    let [x, y] = grip(&tables(editor, 0)?, kind, line)?;
    editor.run("table.selectAt", &json!({ "page": 0, "x": x, "y": y }))?;
    let view = editor.view();
    Ok(view["marked"].as_array().map_or(0, Vec::len))
}

#[test]
fn a_chosen_column_row_or_table_marks_its_own_cells_and_the_empty_ones_too() -> Outcome {
    let mut editor = with_table(2, 3)?;
    assert_eq!(choose(&mut editor, "takeColumn", 1)?, 2);
    assert_eq!(choose(&mut editor, "takeRow", 1)?, 3);
    assert_eq!(choose(&mut editor, "whole", 0)?, 6);
    Ok(())
}

fn flow(editor: &mut Editor, width: Option<u32>) -> Outcome {
    editor.run("surface.flow", &json!({ "width": width }))?;
    editor.view();
    Ok(())
}

#[test]
fn a_line_dragged_on_a_narrow_screen_moves_by_the_same_share_and_keeps_the_table_wide() -> Outcome {
    let mut editor = with_table(2, 3)?;
    let own = widths(&tables(&mut editor, 0)?);
    flow(&mut editor, Some(280))?;
    let shown = tables(&mut editor, 0)?;
    let small = widths(&shown);
    assert!(small[0] < own[0] * 0.8, "{small:?} of {own:?}");
    let [x, y] = grip(&shown, "column", 1)?;
    let to = x + small[0] / 4.0;
    editor.run(
        "table.resizeDrag",
        &json!({ "page": 0, "x": x, "y": y, "toX": to, "toY": y }),
    )?;
    flow(&mut editor, None)?;
    let after = widths(&tables(&mut editor, 0)?);
    let sum = |all: &[f64]| all.iter().sum::<f64>();
    assert!((sum(&after) - sum(&own)).abs() < 0.5, "{after:?}");
    assert!((after[0] - own[0] * 1.25).abs() < 1.0, "{after:?}");
    Ok(())
}

#[test]
fn adding_and_choosing_on_a_narrow_screen_keep_the_widths_too() -> Outcome {
    let mut editor = with_table(2, 3)?;
    let own = widths(&tables(&mut editor, 0)?);
    flow(&mut editor, Some(280))?;
    assert_eq!(choose(&mut editor, "takeColumn", 2)?, 2);
    let [x, y] = grip(&tables(&mut editor, 0)?, "addRow", 1)?;
    editor.run("table.insertAt", &json!({ "page": 0, "x": x, "y": y }))?;
    flow(&mut editor, None)?;
    assert_eq!(widths(&tables(&mut editor, 0)?), own);
    Ok(())
}

#[test]
fn centring_a_chosen_table_reaches_the_empty_last_cell_too() -> Outcome {
    let mut editor = with_table(2, 3)?;
    choose(&mut editor, "whole", 0)?;
    editor.run("para.alignCenter", &json!({}))?;
    let mut found = zip::ZipArchive::new(std::io::Cursor::new(editor.save("new.docx")?))?;
    let mut text = String::new();
    std::io::Read::read_to_string(&mut found.by_name("word/document.xml")?, &mut text)?;
    assert_eq!(text.matches("<w:jc w:val=\"center\"/>").count(), 6);
    Ok(())
}

#[test]
fn cells_are_merged_only_where_more_than_one_is_chosen() -> Outcome {
    let mut editor = with_table(2, 2)?;
    let grey = |editor: &Editor| editor.disabled().to_string().contains("\"table.merge\"");
    assert!(grey(&editor));
    editor.run("table.selectRow", &json!({}))?;
    assert!(!grey(&editor));
    editor.run("table.merge", &json!({}))?;
    assert!(grey(&editor));
    Ok(())
}
