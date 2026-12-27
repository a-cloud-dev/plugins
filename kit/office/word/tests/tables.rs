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
