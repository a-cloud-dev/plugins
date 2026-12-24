use office_grid::{Editor, Place};
use serde_json::{Value, json};

type Outcome = Result<(), String>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");

fn long() -> Result<Editor, String> {
    let mut editor = Editor::open("blank-de.xlsx", BLANK, None)?;
    editor.look_at(Place {
        x: 0.0,
        y: 0.0,
        width: 1200.0,
        height: 900.0,
    });
    editor.run("range.fill", &json!({ "range": "A1:D120", "input": "Tea" }))?;
    editor.run("view.pageBreakPreview", &json!({}))?;
    Ok(editor)
}

fn pages(editor: &mut Editor) -> Vec<Value> {
    editor.window()["pages"]
        .as_array()
        .cloned()
        .unwrap_or_default()
}

fn lines(editor: &mut Editor) -> Vec<(u64, u64)> {
    let height = 20.0;
    pages(editor)
        .iter()
        .map(|page| {
            let top = page[1].as_f64().unwrap_or_default() / height;
            (top.round() as u64, page[4].as_u64().unwrap_or_default())
        })
        .collect()
}

fn pulled(editor: &mut Editor, from: u64, to: u64) -> Outcome {
    editor.run(
        "surface.break",
        &json!({ "rows": true, "from": from, "to": to }),
    )?;
    Ok(())
}

fn scale(editor: &mut Editor) -> Result<u64, String> {
    let setup = editor.ask("pageLayout.pageSetup", &json!({}))?;
    setup["value"]["scale"]
        .as_u64()
        .ok_or_else(|| setup.to_string())
}

#[test]
fn a_flowing_break_pulled_up_is_set_there() -> Outcome {
    let mut editor = long()?;
    let before = lines(&mut editor);
    assert_eq!(before[0], (0, 0));
    assert_eq!(before[1].1, 2);
    pulled(&mut editor, before[1].0, 30)?;
    assert_eq!(lines(&mut editor)[1], (30, 1));
    assert_eq!(scale(&mut editor)?, 100);
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(lines(&mut editor), before);
    Ok(())
}

#[test]
fn a_break_pulled_down_makes_the_page_smaller_until_it_fits() -> Outcome {
    let mut editor = long()?;
    let first = lines(&mut editor)[1].0;
    pulled(&mut editor, first, first + 20)?;
    assert_eq!(lines(&mut editor)[1], (first + 20, 1));
    let small = scale(&mut editor)?;
    assert!((40..100).contains(&small), "{small}");
    Ok(())
}

#[test]
fn a_set_break_pulled_over_another_takes_it_along() -> Outcome {
    let mut editor = long()?;
    let first = lines(&mut editor)[1].0;
    pulled(&mut editor, first, 20)?;
    let next = lines(&mut editor)[2].0;
    pulled(&mut editor, next, 40)?;
    assert_eq!(lines(&mut editor)[1..3], [(20, 1), (40, 1)]);
    pulled(&mut editor, 40, 10)?;
    assert_eq!(lines(&mut editor)[1], (10, 1));
    assert!(!lines(&mut editor).contains(&(20, 1)));
    Ok(())
}

#[test]
fn a_set_break_pulled_out_of_the_pages_is_gone() -> Outcome {
    let mut editor = long()?;
    let before = lines(&mut editor);
    pulled(&mut editor, before[1].0, 30)?;
    pulled(&mut editor, 30, 0)?;
    assert_eq!(lines(&mut editor), before);
    pulled(&mut editor, before[1].0, 30)?;
    pulled(&mut editor, 30, 400)?;
    assert_eq!(lines(&mut editor), before);
    assert_eq!(scale(&mut editor)?, 100);
    Ok(())
}

#[test]
fn the_outer_edge_changes_what_is_printed() -> Outcome {
    let mut editor = long()?;
    pulled(&mut editor, 120, 40)?;
    let shown = pages(&mut editor);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0][3], 800.0);
    pulled(&mut editor, 0, 10)?;
    assert_eq!(pages(&mut editor)[0][1], 200.0);
    editor.run(
        "surface.break",
        &json!({ "rows": false, "from": 4, "to": 2 }),
    )?;
    let setup = editor.ask("pageLayout.pageSetup", &json!({}))?;
    assert_eq!(setup["value"]["print_area"]["end"]["col"], 1, "{setup}");
    Ok(())
}

#[test]
fn a_break_stays_away_from_what_is_no_break() -> Outcome {
    let mut editor = long()?;
    let before = lines(&mut editor);
    pulled(&mut editor, 7, 20)?;
    pulled(&mut editor, before[1].0, before[1].0)?;
    assert_eq!(lines(&mut editor), before);
    assert!(
        editor
            .run("surface.break", &json!({ "rows": true }))
            .is_err()
    );
    Ok(())
}
