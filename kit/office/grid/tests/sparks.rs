use std::collections::BTreeMap;

use office_bridge::Package;
use office_grid::Editor;
use serde_json::{Value, json};

type Outcome<T = ()> = Result<T, Box<dyn std::error::Error>>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");
const NAME: &str = "a.xlsx";

fn numbers() -> Outcome<Editor> {
    let mut editor = Editor::open(NAME, BLANK, None)?;
    for (at, input) in ["1", "5", "2", "4", "3", "6"].iter().enumerate() {
        let cell = format!("{}{}", ["A", "B"][at % 2], at / 2 + 1);
        editor.run("cell.set", &json!({ "cell": cell, "input": input }))?;
    }
    Ok(editor)
}

fn insert(editor: &mut Editor, range: &str, location: &str) -> Outcome<Value> {
    let params = json!({ "type": "column", "range": range, "location": location });
    Ok(editor.run("insert.sparkline", &params)?)
}

fn drawn(editor: &mut Editor) -> usize {
    editor.window()["cells"]
        .to_string()
        .matches("\"spark")
        .count()
}

fn at(editor: &mut Editor, range: &str) -> Outcome<Value> {
    editor.run("selection.set", &json!({ "range": range }))?;
    Ok(editor.status()["spark"].take())
}

fn reopened(editor: &Editor) -> Outcome<Editor> {
    Ok(Editor::open(NAME, &editor.save(NAME)?, None)?)
}

#[test]
fn every_row_or_column_of_the_data_gets_its_own_sparkline() -> Outcome {
    for (range, location, count) in [
        ("A1:B3", "D1:D3", 3),
        ("A1:B3", "A5:B5", 2),
        ("Tabelle1!$A$1:$B$3", "$D$1:$D$3", 3),
        ("A1:B1", "D1", 1),
        ("A1:B3", "D1", 1),
        ("A1:B3", "D1:F1", 3),
    ] {
        let mut editor = numbers()?;
        insert(&mut editor, range, location)?;
        assert_eq!(drawn(&mut editor), count, "{location}");
        assert_eq!(drawn(&mut reopened(&editor)?), count, "{location}");
        editor.run("edit.undo", &json!({}))?;
        assert_eq!(drawn(&mut editor), 0, "{location}");
    }
    Ok(())
}

#[test]
fn a_place_that_does_not_fit_the_data_is_refused() -> Outcome {
    let mut editor = numbers()?;
    for location in ["D1:D4", "D1:E3", "D1:H1", "x"] {
        assert!(
            insert(&mut editor, "A1:B3", location).is_err(),
            "{location}"
        );
    }
    assert_eq!(drawn(&mut editor), 0);
    Ok(())
}

#[test]
fn what_was_made_together_changes_and_goes_together() -> Outcome {
    let mut editor = numbers()?;
    insert(&mut editor, "A1:B3", "D1:D3")?;
    for is_reopened in [false, true] {
        if is_reopened {
            editor = reopened(&editor)?;
        }
        let spark = at(&mut editor, "D2")?;
        let wanted = [&json!("column"), &json!("A1:B3"), &json!("D1:D3")];
        let [kind, range, place] = ["type", "range", "location"].map(|key| &spark[key]);
        assert_eq!([kind, range, place], wanted);
        let look = json!({ "type": "line", "markers": true, "color": "C00000" });
        editor.run("sparkline.change", &look)?;
        for cell in ["D1", "D3"] {
            let spark = at(&mut editor, cell)?;
            assert_eq!(spark["type"], "line");
            assert_eq!(spark["markers"], true);
            assert_eq!(spark["color"], "#C00000");
        }
        editor.run("edit.undo", &json!({}))?;
        assert_eq!(at(&mut editor, "D1")?["type"], "column");
    }
    editor.run("sparkline.clear", &json!({}))?;
    assert_eq!(drawn(&mut editor), 2);
    assert!(at(&mut editor, "D1")?.is_null());
    at(&mut editor, "D2")?;
    editor.run("sparkline.clear", &json!({ "group": true }))?;
    assert_eq!(drawn(&mut reopened(&editor)?), 0);
    Ok(())
}

#[test]
fn other_data_keep_the_look() -> Outcome {
    let mut editor = numbers()?;
    insert(&mut editor, "A1:B3", "D1:D3")?;
    at(&mut editor, "D1")?;
    editor.run("sparkline.change", &json!({ "color": "C00000" }))?;
    let params = json!({ "range": "A1:B2", "location": "E1:E2" });
    editor.run("sparkline.change", &params)?;
    assert_eq!(drawn(&mut editor), 2);
    assert_eq!(at(&mut editor, "E2")?["color"], "#C00000");
    assert!(at(&mut editor, "D1")?.is_null());
    Ok(())
}

#[test]
fn a_protected_sheet_keeps_its_sparklines() -> Outcome {
    let mut editor = numbers()?;
    insert(&mut editor, "A1:B3", "D1:D3")?;
    at(&mut editor, "D1")?;
    editor.run("review.protectSheet", &json!({}))?;
    for (id, params) in [
        ("sparkline.clear", json!({})),
        ("sparkline.change", json!({ "type": "line" })),
        (
            "insert.sparkline",
            json!({ "range": "A1:B1", "location": "F1" }),
        ),
    ] {
        assert!(editor.run(id, &params).is_err(), "{id}");
    }
    Ok(())
}

const SHEET: &str = "xl/worksheets/sheet1.xml";
const FORM: &str = " lineWeight=\"2.25\" high=\"1\" low=\"1\" negative=\"1\" displayXAxis=\"1\"";
const COLORS: &str = "<x14:colorNegative theme=\"5\"/><x14:colorAxis rgb=\"FF000000\"/><x14:colorMarkers theme=\"4\" tint=\"-0.5\"/><x14:colorFirst rgb=\"FFD00000\"/><x14:colorLast rgb=\"FFD00000\"/><x14:colorHigh rgb=\"FF00B050\"/><x14:colorLow rgb=\"FFFFC000\"/>";

fn sheet(file: &[u8]) -> Outcome<String> {
    let mut package = Package::open(file).ok_or("no package")?;
    Ok(String::from_utf8(package.read(SHEET).ok_or("no sheet")?)?)
}

fn foreign() -> Outcome<Vec<u8>> {
    let mut editor = numbers()?;
    insert(&mut editor, "A1:B3", "D1:D3")?;
    let saved = editor.save(NAME)?;
    let text = sheet(&saved)?;
    let start = text.find("<x14:colorNegative").ok_or("no colours")?;
    let end = text.find("<x14:sparklines>").ok_or("no members")?;
    let text = format!("{}{COLORS}{}", &text[..start], &text[end..]);
    let text = text.replacen(
        "<x14:sparklineGroup ",
        &format!("<x14:sparklineGroup{FORM} "),
        1,
    );
    let changed = BTreeMap::from([(SHEET.to_owned(), text.into_bytes())]);
    let package = Package::open(&saved).ok_or("no package")?;
    Ok(package.with(&changed).ok_or("not written")?)
}

#[test]
fn points_colours_and_weight_of_a_file_from_excel_stay() -> Outcome {
    let mut editor = Editor::open(NAME, &foreign()?, None)?;
    for _ in 0..2 {
        let text = sheet(&editor.save(NAME)?)?;
        assert!(text.contains(COLORS), "{text}");
        for part in FORM.split_whitespace() {
            assert!(text.contains(&format!(" {part}")), "{part}");
        }
        at(&mut editor, "D1")?;
        editor.run("sparkline.change", &json!({ "type": "line" }))?;
    }
    let spark = at(&mut editor, "D2")?;
    let points = ["high", "low", "first", "last", "negative"].map(|name| spark[name] == true);
    assert_eq!(points, [true, true, false, false, true]);
    Ok(())
}

#[test]
fn points_switch_on_and_off_and_are_drawn_in_their_colour() -> Outcome {
    let mut editor = Editor::open(NAME, &foreign()?, None)?;
    let green = |editor: &mut Editor| {
        let cells = editor.window()["cells"].to_string();
        cells.contains("[0,176,80,255]")
    };
    assert!(green(&mut editor));
    at(&mut editor, "D3")?;
    editor.run("sparkline.change", &json!({ "high": false }))?;
    assert!(!green(&mut editor));
    let mut again = reopened(&editor)?;
    assert_eq!(at(&mut again, "D1")?["high"], false);
    again.run("sparkline.change", &json!({ "high": true }))?;
    assert!(green(&mut again));
    Ok(())
}

#[test]
fn a_single_sparkline_can_mark_its_points_too() -> Outcome {
    let mut editor = numbers()?;
    insert(&mut editor, "A1:B1", "D1")?;
    insert(&mut editor, "A2:B2", "D2")?;
    at(&mut editor, "D1")?;
    editor.run("sparkline.change", &json!({ "low": true }))?;
    let mut again = reopened(&editor)?;
    assert_eq!(at(&mut again, "D1")?["low"], true);
    assert_eq!(at(&mut again, "D2")?["low"], false);
    assert_eq!(at(&mut again, "D1")?["together"], 1);
    Ok(())
}
