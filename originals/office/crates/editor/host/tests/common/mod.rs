use acloud_editor::{Editor, EditorError, SpreadsheetEditor};
use gridcraft_engine::Session;
use gridcraft_engine::io::save_bytes;
use serde_json::{Value, json};

fn fail(e: impl std::fmt::Display) -> EditorError {
    EditorError::Command(e.to_string())
}

pub fn workbook() -> Result<Vec<u8>, EditorError> {
    let mut session = Session::new();
    session.new_workbook();
    let rows = [
        ("A1", "Item"),
        ("B1", "Qty"),
        ("C1", "Price"),
        ("A2", "Pen"),
        ("B2", "4"),
        ("C2", "1.5"),
        ("A3", "Ink"),
        ("B3", "2"),
        ("C3", "7.25"),
        ("D2", "=B2*C2"),
        ("D3", "=B3*C3"),
        ("D4", "=SUM(D2:D3)"),
    ];
    for (cell, input) in rows {
        session
            .execute("cell.set", json!({"cell": cell, "input": input}))
            .map_err(fail)?;
    }
    session
        .execute("home.bold", json!({"range": "A1:D1"}))
        .map_err(fail)?;
    let doc = session.doc().map_err(fail)?;
    save_bytes(&doc.wb, "book.xlsx").map_err(fail)
}

pub fn editor() -> Result<SpreadsheetEditor, EditorError> {
    SpreadsheetEditor::open("book.xlsx", &workbook()?)
}

fn texts(view: &Value) -> Vec<(u64, u64, String)> {
    view["cells"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|c| {
            (
                c["r"].as_u64().unwrap_or(0),
                c["c"].as_u64().unwrap_or(0),
                c["t"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect()
}

pub fn text_at(editor: &mut SpreadsheetEditor, row: u64, col: u64) -> Result<String, EditorError> {
    let view = editor.view(&json!({}))?;
    Ok(texts(&view)
        .into_iter()
        .find(|(r, c, _)| *r == row && *c == col)
        .map(|(_, _, t)| t)
        .unwrap_or_default())
}
