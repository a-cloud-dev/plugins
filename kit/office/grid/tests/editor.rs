use office_grid::{Editor, Place};
use serde_json::{Value, json};

type Outcome = Result<(), String>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");
const BUDGET: &[u8] = include_bytes!("../../../../plugins/office/templates/budget-de.xlsx");

fn opened(name: &str, bytes: &[u8]) -> Result<Editor, String> {
    let mut editor = Editor::open(name, bytes, None)?;
    editor.speak("de");
    editor.look_at(Place {
        x: 0.0,
        y: 0.0,
        width: 1200.0,
        height: 900.0,
    });
    Ok(editor)
}

fn typed(editor: &mut Editor, cell: &str, text: &str, then: &str) -> Outcome {
    editor.run("edit.goTo", &json!({ "reference": cell }))?;
    editor.run("surface.enter", &json!({ "text": text, "then": then }))?;
    Ok(())
}

fn shown(editor: &mut Editor, cell: &str) -> Result<Value, String> {
    editor.run("edit.goTo", &json!({ "reference": cell }))?;
    Ok(editor.view()["cell"]["text"].clone())
}

fn active(editor: &mut Editor) -> Value {
    editor.view()["cell"]["name"].clone()
}

fn chosen(editor: &mut Editor, area: &str) -> Outcome {
    editor.run("edit.goTo", &json!({ "reference": area }))?;
    Ok(())
}

fn budget() -> Result<Editor, String> {
    opened("budget-de.xlsx", BUDGET)
}

fn sheets(editor: &mut Editor) -> Vec<String> {
    let view = editor.view();
    let names = view["sheets"].as_array().into_iter().flatten();
    names.map(|sheet| sheet["name"].to_string()).collect()
}

#[test]
fn a_date_widens_its_column_and_one_undo_takes_both_back() -> Outcome {
    let mut editor = opened("blank-de.xlsx", BLANK)?;
    let width = |editor: &mut Editor| editor.window()["cols"].clone();
    let before = width(&mut editor);
    typed(&mut editor, "A1", "31.12.2026", "stay")?;
    assert_ne!(width(&mut editor), before);
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(width(&mut editor), before);
    typed(&mut editor, "A1", "12", "stay")?;
    assert_eq!(width(&mut editor), before);
    Ok(())
}

#[test]
fn a_changed_number_reaches_every_sum_and_the_saved_file() -> Outcome {
    let mut editor = budget()?;
    typed(&mut editor, "B4", "1.000,5", "down")?;
    assert_eq!(shown(&mut editor, "B4")?, "1000,5");
    chosen(&mut editor, "B13")?;
    assert_eq!(editor.view()["cell"]["shown"], "1.665,50");
    let saved = editor.save("budget-de.xlsx")?;
    let mut again = opened("budget-de.xlsx", &saved)?;
    chosen(&mut again, "B13")?;
    assert_eq!(again.view()["cell"]["shown"], "1.665,50");
    assert_eq!(again.view()["cell"]["text"], "=SUMME(B4:B12)");
    assert!(again.warnings().is_empty());
    Ok(())
}

#[test]
fn enter_after_tabs_returns_to_the_first_column() -> Outcome {
    let mut editor = budget()?;
    typed(&mut editor, "F4", "1", "right")?;
    for (then, cell) in [
        ("right", "H4"),
        ("down", "F5"),
        ("down", "F6"),
        ("up", "F5"),
        ("left", "E5"),
    ] {
        editor.run("surface.enter", &json!({ "text": "2", "then": then }))?;
        assert_eq!(active(&mut editor), cell, "{then}");
    }
    Ok(())
}

#[test]
fn enter_stays_inside_a_chosen_area() -> Outcome {
    let mut editor = budget()?;
    chosen(&mut editor, "F4:G5")?;
    let mut seen = Vec::new();
    for _ in 0..4 {
        editor.run("surface.step", &json!({ "then": "down" }))?;
        seen.push(active(&mut editor));
    }
    assert_eq!(seen, ["F5", "G4", "G5", "F4"]);
    Ok(())
}

#[test]
fn home_leads_to_the_first_cell_and_extends_from_the_cell_one_began_in() -> Outcome {
    let mut editor = budget()?;
    let mut home = |from: &str, params: Value| -> Result<(Value, String), String> {
        chosen(&mut editor, from)?;
        editor.run("surface.home", &params)?;
        let view = editor.view();
        Ok((active(&mut editor), view["ranges"].to_string()))
    };
    assert_eq!(home("D7", json!({}))?.0, "B7");
    assert_eq!(home("D7", json!({ "far": true }))?.0, "B4");
    let (cell, ranges) = home("C5:E6", json!({ "extend": true }))?;
    assert_eq!((cell, ranges.as_str()), (json!("C5"), "[[4,1,5,2]]"));
    editor.run("view.unfreezePanes", &json!({}))?;
    let mut home = |from: &str, params: Value| -> Result<Value, String> {
        chosen(&mut editor, from)?;
        editor.run("surface.home", &params)?;
        Ok(editor.view()["ranges"].clone())
    };
    assert_eq!(home("D7", json!({}))?, json!([[6, 0, 6, 0]]));
    let all = json!({ "extend": true, "far": true });
    assert_eq!(home("C5", all)?, json!([[0, 0, 4, 3]]));
    Ok(())
}

#[test]
fn a_checked_entry_is_held_back_until_it_fits() -> Outcome {
    let mut editor = budget()?;
    chosen(&mut editor, "F4")?;
    editor.run(
        "data.validation",
        &json!({ "type": "list", "formula1": "Offen,Fertig" }),
    )?;
    let mut enter = |text: &str, check: bool| -> Result<Value, String> {
        chosen(&mut editor, "F4")?;
        let params = json!({ "text": text, "then": "down", "check": check });
        Ok(editor.run("surface.enter", &params)?["value"].clone())
    };
    assert_eq!(enter("Quatsch", true)?["ok"], false);
    assert_eq!(enter("Offen", true)?, Value::Null);
    assert_eq!(enter("Quatsch", false)?, Value::Null);
    assert_eq!(shown(&mut editor, "F4")?, "Quatsch");
    Ok(())
}

#[test]
fn new_sheets_carry_german_names() -> Outcome {
    let mut editor = budget()?;
    editor.run("home.insertSheet", &json!({}))?;
    let names = sheets(&mut editor);
    assert_eq!(names.len(), 2);
    assert!(
        names.iter().any(|name| name.contains("Tabelle")),
        "{names:?}"
    );
    Ok(())
}

#[test]
fn an_undone_entry_is_gone_in_one_step() -> Outcome {
    let mut editor = budget()?;
    typed(&mut editor, "B4", "12 €", "down")?;
    chosen(&mut editor, "B4")?;
    assert!(
        editor.view()["cell"]["shown"]
            .as_str()
            .unwrap()
            .contains('€')
    );
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(shown(&mut editor, "B4")?, "900");
    assert_eq!(editor.view()["undo"], Value::Null);
    Ok(())
}

#[test]
fn a_question_leaves_the_history_and_the_file_alone() -> Outcome {
    let mut editor = budget()?;
    typed(&mut editor, "B4", "5", "down")?;
    editor.run("edit.undo", &json!({}))?;
    let before = editor.view();
    for id in [
        "pageLayout.pageSetup",
        "pageLayout.headerFooter",
        "data.outlineSettings",
        "data.scenarioManager",
        "home.manageRules",
        "formulas.nameManager",
        "formulas.calculationOptions",
        "formulas.recentlyUsed",
    ] {
        editor.ask(id, &json!({}))?;
        let after = editor.view();
        for key in ["revision", "undo", "redo", "dirty"] {
            assert_eq!(after[key], before[key], "{id} {key}");
        }
    }
    editor.run("edit.redo", &json!({}))?;
    assert_eq!(shown(&mut editor, "B4")?, "5");
    Ok(())
}

#[test]
fn the_view_repeats_the_window_only_after_a_change() -> Outcome {
    let mut editor = budget()?;
    assert!(editor.view()["window"].is_object());
    chosen(&mut editor, "C5")?;
    assert!(editor.view()["window"].is_null());
    typed(&mut editor, "C5", "7", "stay")?;
    assert!(editor.view()["window"].is_object());
    Ok(())
}

#[test]
fn equal_cells_share_a_style_and_rules_get_their_own() -> Outcome {
    let mut editor = budget()?;
    let style = |editor: &mut Editor, row: u64| {
        let window = editor.window();
        let cells = window["cells"].as_array().into_iter().flatten();
        let mut own = cells.filter(|cell| cell[0] == row && cell[1] == 1);
        let at = own.next().and_then(|cell| cell[3].as_u64());
        at.map(|at| window["styles"][at as usize].clone())
    };
    assert_eq!(style(&mut editor, 3), style(&mut editor, 5));
    chosen(&mut editor, "B4:B8")?;
    editor
        .run(
            "home.conditionalFormat",
            &json!({ "rule": { "type": "cellIs", "operator": "greater", "value": "500", "preset": "lightRedFill" } }),
        )?;
    assert_ne!(style(&mut editor, 3), style(&mut editor, 5));
    assert_eq!(style(&mut editor, 5), style(&mut editor, 7));
    Ok(())
}

#[test]
fn pages_are_printed_and_kept_as_pdf() -> Outcome {
    let mut editor = budget()?;
    let pages = editor.pages("budget-de", false);
    assert_eq!(pages.as_array().unwrap().len(), 1);
    assert!(editor.save("budget-de.pdf").unwrap().starts_with(b"%PDF-"));
    editor.run("view.pageBreakPreview", &json!({}))?;
    assert!(
        !editor.view()["window"]["pages"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    Ok(())
}

#[test]
fn copied_german_numbers_come_back_as_numbers() -> Outcome {
    let mut editor = budget()?;
    chosen(&mut editor, "B4:C5")?;
    let copied = editor.copied(false);
    let text = copied["text"].as_str().unwrap().to_string();
    chosen(&mut editor, "F4")?;
    editor.run("edit.paste", &json!({ "text": text }))?;
    typed(&mut editor, "F6", "=SUMME(F4:G5)", "stay")?;
    assert_eq!(editor.view()["cell"]["shown"], "2454");
    Ok(())
}

#[test]
fn a_filter_lists_every_value_of_its_column() -> Outcome {
    let mut editor = budget()?;
    chosen(&mut editor, "A3:D8")?;
    editor.run("data.filter", &json!({}))?;
    let choices = editor.choices(0).to_string();
    for name in ["Miete", "Einkauf", "Transport", "Freizeit", "Sonstiges"] {
        assert!(choices.contains(name), "{name}");
    }
    Ok(())
}

#[test]
fn grouped_rows_are_drawn_with_their_level() -> Outcome {
    let mut editor = budget()?;
    chosen(&mut editor, "4:6")?;
    editor.run("data.group", &json!({ "rows": true }))?;
    let rows = editor.view()["window"]["outline"]["rows"].clone();
    assert_eq!(rows["levels"], 1);
    assert_eq!(rows["groups"][0][1], 3);
    assert_eq!(rows["groups"][0][2], 5);
    Ok(())
}

#[test]
fn a_broken_file_is_refused() -> Outcome {
    assert!(Editor::open("kaputt.xlsx", &BUDGET[..2000], None).is_err());
    Ok(())
}

fn line(window: &Value, side: &str, at: u64) -> Option<(f64, f64)> {
    let found = window[side].as_array()?.iter().find(|line| line[0] == at)?;
    Some((found[1].as_f64()?, found[2].as_f64()?))
}

#[test]
fn page_layout_keeps_every_cell_between_the_margins_of_a_page() -> Outcome {
    let mut editor = budget()?;
    editor.run("cell.set", &json!({ "cell": "A70", "input": "Ende" }))?;
    let plain = editor.view()["window"].take();
    editor.run("view.pageLayout", &json!({}))?;
    editor.look_at(office_grid::Place {
        x: 0.0,
        y: 0.0,
        width: 3000.0,
        height: 5000.0,
    });
    let window = editor.view()["window"].take();
    let leaves = window["paper"]["leaves"].as_array().ok_or("no pages")?;
    assert!(leaves.iter().any(|leaf| leaf["number"] == 1));
    assert!(leaves.iter().any(|leaf| leaf["number"].is_null()));
    assert!(leaves.len() > 1);
    for at in 0..70 {
        let (start, size) = line(&window, "rows", at).ok_or("no row")?;
        let inside = leaves.iter().any(|leaf| {
            let (top, high) = (leaf["body"][1].as_f64(), leaf["body"][3].as_f64());
            top.zip(high)
                .is_some_and(|(top, high)| start >= top - 0.01 && start + size <= top + high + 0.01)
        });
        assert!(inside, "row {at}");
        if let Some((_, before)) = line(&plain, "rows", at) {
            assert!((before - size).abs() < 0.01, "row {at}");
        }
    }
    assert_eq!(plain["paper"], Value::Null);
    Ok(())
}

#[test]
fn page_layout_grows_by_a_page_when_the_pointer_leaves_the_last_one() -> Outcome {
    let mut editor = budget()?;
    editor.run("view.pageLayout", &json!({}))?;
    let end = |view: &Value| view["window"]["paper"]["end"][0].as_f64();
    let before = end(&editor.view()).ok_or("no end")?;
    editor.run("selection.set", &json!({ "range": "A200" }))?;
    let after = editor.view();
    assert!(end(&after).ok_or("not told again")? > before);
    let place = after["cell"]["frame"][1].as_f64().ok_or("no frame")?;
    assert_eq!(
        line(&after["window"], "rows", 199).map(|found| found.0),
        None
    );
    assert!(place < end(&after).ok_or("no end")?);
    Ok(())
}
