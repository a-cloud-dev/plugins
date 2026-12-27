use serde_json::{Value, json};

use super::{BLANK, Done, Table};

fn three_by_three() -> Result<Table, String> {
    let mut table = Table::with(BLANK, 2)?;
    table.run(0, "insert.table", json!({ "rows": 3, "cols": 3 }))?;
    table.write(0, "Miete")?;
    table.agree()?;
    table.find(1, "Miete")?;
    table.run(1, "caret.right", json!({}))?;
    Ok(table)
}

fn lines(table: &mut Table, who: usize) -> Result<Value, String> {
    table.run(who, "surface.tables", json!({ "page": 0 }))
}

fn middle_of(held: &Value, kind: &str) -> Result<[f64; 2], String> {
    let grips = held["grips"].as_array().ok_or("no grips")?;
    let found = grips
        .iter()
        .find(|grip| grip[4] == kind && grip[5] == 1)
        .ok_or("no such line")?;
    let side = |at: usize| found[at].as_f64().unwrap_or_default();
    Ok([side(0) + side(2) / 2.0, side(1) + side(3) / 2.0])
}

#[test]
fn what_one_types_stays_while_the_other_drags_a_line_of_the_same_table() -> Done {
    let mut table = three_by_three()?;
    let before = lines(&mut table, 0)?;
    let [x, y] = middle_of(&before, "column")?;
    for letter in " Mai".chars() {
        table.write(1, &letter.to_string())?;
    }
    let drag = json!({ "page": 0, "x": x, "y": y, "toX": x + 40.0, "toY": y });
    table.run(0, "table.resizeDrag", drag)?;
    assert!(table.agree()?.contains("Miete Mai"));
    let after = lines(&mut table, 0)?;
    assert_ne!(after["tables"][0]["cols"], before["tables"][0]["cols"]);
    assert_eq!(after["tables"], lines(&mut table, 1)?["tables"]);
    Ok(())
}

#[test]
fn what_one_types_stays_while_the_other_adds_a_row_and_a_column_with_the_plus() -> Done {
    let mut table = three_by_three()?;
    for kind in ["addRow", "addColumn"] {
        let held = lines(&mut table, 0)?;
        let [x, y] = middle_of(&held, kind)?;
        table.write(1, "!")?;
        table.run(0, "table.insertAt", json!({ "page": 0, "x": x, "y": y }))?;
        table.agree()?;
    }
    assert!(table.agree()?.contains("Miete!!"));
    let held = lines(&mut table, 1)?;
    assert_eq!(held["tables"][0]["rows"].as_array().map(Vec::len), Some(4));
    assert_eq!(held["tables"][0]["cols"].as_array().map(Vec::len), Some(5));
    Ok(())
}
