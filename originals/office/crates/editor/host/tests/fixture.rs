use acloud_editor::{Editor, EditorError, SpreadsheetEditor};
use gridcraft_engine::Session;
use gridcraft_engine::io::save_bytes;
use serde_json::{Value, json};

type Check = Result<(), EditorError>;

const PATH: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../server/resources/e2e/fixtures/budget.xlsx"
);

fn fail(e: impl std::fmt::Display) -> EditorError {
    EditorError::Command(e.to_string())
}

const ROWS: [(&str, [u32; 4]); 8] = [
    ("Rent", [4200, 4200, 4200, 4400]),
    ("Salaries", [18500, 18500, 19200, 19200]),
    ("Software", [1250, 1310, 1310, 1480]),
    ("Travel", [2300, 1750, 3100, 2650]),
    ("Marketing", [3800, 4200, 5600, 6100]),
    ("Equipment", [900, 2400, 650, 1100]),
    ("Training", [600, 600, 1500, 900]),
    ("Utilities", [740, 690, 710, 805]),
];

fn run(session: &mut Session, id: &str, params: Value) -> Check {
    session.execute(id, params).map(|_| ()).map_err(fail)
}

fn style(s: &mut Session, last: usize) -> Check {
    run(s, "home.bold", json!({"range": "A1:F1", "on": true}))?;
    run(
        s,
        "home.fillColor",
        json!({"range": "A1:F1", "color": "#DCE6F2"}),
    )?;
    run(s, "home.alignRight", json!({"range": "B1:F1"}))?;
    run(
        s,
        "home.numberFormat",
        json!({"range": format!("B2:F{last}"), "format": "Currency"}),
    )?;
    run(
        s,
        "home.bold",
        json!({"range": format!("A{last}:F{last}"), "on": true}),
    )?;
    run(
        s,
        "home.borders",
        json!({"range": format!("A{last}:F{last}"), "preset": "top"}),
    )?;
    run(s, "home.columnWidth", json!({"cols": "A:A", "width": 140}))?;
    run(s, "home.columnWidth", json!({"cols": "B:F", "width": 92}))?;
    run(s, "view.freezePanes", json!({"cell": "B2"}))?;
    run(s, "home.insertSheet", json!({"name": "Notes"}))?;
    run(
        s,
        "cell.set",
        json!({"cell": "A1", "input": "Budget notes"}),
    )?;
    run(s, "sheet.activate", json!({"sheet": 0}))?;
    run(s, "selection.set", json!({"range": "B2"}))?;
    Ok(())
}

fn generate() -> Result<Vec<u8>, EditorError> {
    let mut s = Session::new();
    s.new_workbook();
    for (i, head) in ["Category", "Q1", "Q2", "Q3", "Q4", "Total"]
        .iter()
        .enumerate()
    {
        let cell = format!("{}1", (b'A' + i as u8) as char);
        run(&mut s, "cell.set", json!({"cell": cell, "input": head}))?;
    }
    for (r, (name, quarters)) in ROWS.iter().enumerate() {
        let row = r + 2;
        run(
            &mut s,
            "cell.set",
            json!({"cell": format!("A{row}"), "input": name}),
        )?;
        for (q, value) in quarters.iter().enumerate() {
            let cell = format!("{}{row}", (b'B' + q as u8) as char);
            run(
                &mut s,
                "cell.set",
                json!({"cell": cell, "input": value.to_string()}),
            )?;
        }
        run(
            &mut s,
            "cell.set",
            json!({"cell": format!("F{row}"), "input": format!("=SUM(B{row}:E{row})")}),
        )?;
    }
    let last = ROWS.len() + 2;
    run(
        &mut s,
        "cell.set",
        json!({"cell": format!("A{last}"), "input": "Total"}),
    )?;
    for col in ["B", "C", "D", "E", "F"] {
        run(
            &mut s,
            "cell.set",
            json!({"cell": format!("{col}{last}"), "input": format!("=SUM({col}2:{col}{})", last - 1)}),
        )?;
    }
    style(&mut s, last)?;
    let doc = s.doc().map_err(fail)?;
    save_bytes(&doc.wb, "budget.xlsx").map_err(fail)
}

#[test]
fn the_budget_fixture_is_generated_and_opens_with_its_formatting() -> Check {
    let bytes = generate()?;
    if std::env::var("UPDATE_FIXTURES").is_ok() {
        std::fs::write(PATH, &bytes).map_err(|e| EditorError::Save(e.to_string()))?;
    }
    let recorded = std::fs::read(PATH).map_err(|e| EditorError::Open(e.to_string()))?;
    let mut e = SpreadsheetEditor::open("budget.xlsx", &recorded)?;
    let view = e.view(&json!({}))?;
    assert_eq!(view["freeze"], json!({"rows": 1, "cols": 1}));
    assert_eq!(view["sheets"].as_array().map(Vec::len), Some(2));
    let cells = view["cells"].as_array().cloned().unwrap_or_default();
    let at = |r: u64, c: u64| {
        cells
            .iter()
            .find(|x| x["r"] == r && x["c"] == c)
            .cloned()
            .unwrap_or_default()
    };
    assert_eq!(at(0, 0)["b"], true);
    assert_eq!(
        at(1, 5)["t"]
            .as_str()
            .unwrap_or_default()
            .replace(['\u{a0}', ' '], ""),
        "$17,000.00".replace(' ', "")
    );
    assert!(at(9, 1)["f"] == true && at(9, 1)["b"] == true);
    assert!(at(0, 0)["bg"].is_string());
    Ok(())
}
