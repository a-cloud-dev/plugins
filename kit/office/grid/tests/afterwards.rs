use office_grid::Editor;
use serde_json::{Value, json};

type Outcome<T = ()> = Result<T, String>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");
const NAME: &str = "a.xlsx";
const ROWS: [[&str; 2]; 5] = [
    ["Name", "Menge"],
    ["Eins", "10"],
    ["Zwei", "20"],
    ["Drei", "30"],
    ["Vier", "40"],
];

fn listed() -> Outcome<Editor> {
    let mut editor = Editor::open(NAME, BLANK, None)?;
    for (row, texts) in ROWS.iter().enumerate() {
        for (column, text) in ["A", "B"].iter().zip(texts) {
            let cell = format!("{column}{}", row + 1);
            editor.run("cell.set", &json!({ "cell": cell, "input": text }))?;
        }
    }
    editor.run("selection.set", &json!({ "range": "A1:B5" }))?;
    Ok(editor)
}

fn reopened(editor: &Editor) -> Outcome<Editor> {
    Editor::open(NAME, &editor.save(NAME)?, None)
}

fn shown(editor: &mut Editor, cell: &str) -> Outcome<String> {
    editor.run("edit.goTo", &json!({ "reference": cell }))?;
    let shown = editor.view()["cell"]["shown"].take();
    Ok(shown.as_str().unwrap_or_default().to_owned())
}

fn chart(editor: &mut Editor) -> Value {
    let id = editor.window()["objects"][0]["id"].as_u64();
    let id = id.and_then(|id| u32::try_from(id).ok()).unwrap_or_default();
    editor.drawing(id, [480.0, 320.0])
}

#[test]
fn a_filter_of_a_table_is_taken_away_after_opening_again() -> Outcome {
    let mut editor = listed()?;
    editor.run("insert.table", &json!({ "range": "A1:B5", "header": true }))?;
    let all = editor.window()["rows"].take();
    let params = json!({ "column": 0, "values": ["Eins"] });
    editor.run("data.filterBy", &params)?;
    let few = editor.window()["rows"].take();
    assert_ne!(all, few);

    let mut again = reopened(&editor)?;
    assert_eq!(again.window()["rows"], few);
    again.run("selection.set", &json!({ "range": "A1" }))?;
    again.run("data.clearFilter", &json!({}))?;
    assert_eq!(again.window()["rows"], all);
    Ok(())
}

#[test]
fn a_pivot_table_counts_the_new_range_after_opening_again() -> Outcome {
    let mut editor = listed()?;
    let made = json!({
        "source": "A1:B5", "destination": "D1", "rows": ["Name"],
        "values": [{ "field": "Menge", "func": "sum" }],
    });
    editor.run("insert.pivotTable", &made)?;
    editor.run("selection.set", &json!({ "range": "D2" }))?;
    editor.run("insert.pivotChart", &json!({}))?;
    editor.run("selection.set", &json!({ "range": "D2" }))?;
    editor.run("pivot.changeSource", &json!({ "source": "A1:B3" }))?;
    assert_eq!(shown(&mut editor, "E4")?, "30");

    let mut again = reopened(&editor)?;
    let before = chart(&mut again);
    assert_eq!(before, chart(&mut editor));
    for (cell, input) in [("B3", "25"), ("B5", "4000")] {
        again.run("cell.set", &json!({ "cell": cell, "input": input }))?;
    }
    again.run("selection.set", &json!({ "range": "D2" }))?;
    again.run("pivot.refresh", &json!({}))?;
    assert_eq!(shown(&mut again, "E4")?, "35");
    assert_ne!(before, chart(&mut again));
    Ok(())
}

#[test]
fn rows_and_columns_of_a_chart_are_switched_back_after_opening_again() -> Outcome {
    let mut editor = listed()?;
    editor.run("insert.chart", &json!({ "type": "column" }))?;
    let first = chart(&mut editor);
    let id = editor.window()["objects"][0]["id"].take();
    editor.run("chart.switchRowColumn", &json!({ "chart": id }))?;
    let mut again = reopened(&editor)?;
    assert_ne!(first, chart(&mut again));
    let id = again.window()["objects"][0]["id"].take();
    again.run("chart.switchRowColumn", &json!({ "chart": id }))?;
    assert_eq!(first, chart(&mut again));
    Ok(())
}

#[test]
fn a_protected_sheet_opens_with_its_password_only() -> Outcome {
    let mut editor = listed()?;
    editor.run("review.protectSheet", &json!({ "password": "x" }))?;
    let mut again = reopened(&editor)?;
    let change = json!({ "cell": "A1", "input": "Neu" });
    assert!(again.run("cell.set", &change).is_err());
    let wrong = again.run("review.unprotectSheet", &json!({ "password": "y" }));
    assert!(wrong.is_err());
    again.run("review.unprotectSheet", &json!({ "password": "x" }))?;
    again.run("cell.set", &change).map(drop)
}

#[test]
fn two_tables_on_a_sheet_are_filtered_each_for_itself() -> Outcome {
    let mut editor = listed()?;
    for (cell, input) in [
        ("A8", "Ort"),
        ("A9", "Kiel"),
        ("A10", "Bonn"),
        ("A11", "Kiel"),
    ] {
        editor.run("cell.set", &json!({ "cell": cell, "input": input }))?;
    }
    let all = editor.window()["rows"].take();
    for (range, column, value) in [("A1:B5", "A", "Zwei"), ("A8:A11", "A", "Bonn")] {
        editor.run("insert.table", &json!({ "range": range, "header": true }))?;
        let cell = range.split(':').next();
        editor.run("selection.set", &json!({ "range": cell }))?;
        let params = json!({ "column": column, "values": [value] });
        editor.run("data.filterBy", &params)?;
    }
    let few = editor.window()["rows"].take();

    let mut again = reopened(&editor)?;
    assert_eq!(again.window()["rows"], few);
    for cell in ["A1", "A8"] {
        assert_ne!(again.window()["rows"], all);
        again.run("selection.set", &json!({ "range": cell }))?;
        again.run("data.clearFilter", &json!({}))?;
    }
    assert_eq!(again.window()["rows"], all);
    Ok(())
}
