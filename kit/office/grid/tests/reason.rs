use office_grid::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), String>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");

fn filled(cells: &[(&str, &str)]) -> Result<Editor, String> {
    let mut editor = Editor::open("blank-de.xlsx", BLANK, None)?;
    editor.speak("de");
    for (cell, text) in cells {
        editor.run("edit.goTo", &json!({ "reference": cell }))?;
        editor.run("surface.enter", &json!({ "text": text, "then": "stay" }))?;
    }
    Ok(editor)
}

fn why(cells: &[(&str, &str)]) -> Result<Value, String> {
    Ok(filled(cells)?.ask("surface.why", &json!({}))?["value"].take())
}

#[test]
fn a_text_among_numbers_is_named_with_its_cell() -> Outcome {
    let said = why(&[("A1", "5"), ("A2", "12 Stück"), ("B1", "=A1*(A2+1)")])?;
    assert_eq!(said["error"], "#WERT!");
    assert_eq!(said["at"], Value::Null);
    let text = json!({ "kind": "text", "at": "A2", "text": "12 Stück" });
    assert_eq!(said["why"], text);
    Ok(())
}

#[test]
fn an_error_that_comes_from_elsewhere_leads_to_where_it_began() -> Outcome {
    let chain = [
        ("A1", "7"),
        ("C3", "=A1/A9"),
        ("D3", "=C3+1"),
        ("E3", "=SUMME(C3:D3)"),
    ];
    let said = why(&chain)?;
    assert_eq!(
        (&said["error"], &said["at"]),
        (&json!("#DIV/0!"), &json!("C3"))
    );
    let zero = json!({ "kind": "zero", "at": "A9", "empty": true, "part": "A9" });
    assert_eq!(said["why"], zero);
    Ok(())
}

#[test]
fn a_divisor_that_is_worked_out_is_written_down() -> Outcome {
    let said = why(&[
        ("A1", "4"),
        ("A2", "4"),
        ("B1", "=WENN(A1=4;10/(A1-A2);1/0)"),
    ])?;
    let zero = json!({ "kind": "zero", "at": null, "empty": false, "part": "A1-A2" });
    assert_eq!(said["why"], zero);
    Ok(())
}

#[test]
fn a_lookup_says_what_is_missing_and_what_is_nearly_the_same() -> Outcome {
    let list = [("A1", "'4711"), ("A2", "Tee "), ("B1", "3"), ("B2", "4")];
    let asked = |formula: &str| -> Result<Value, String> {
        let mut editor = filled(&list)?;
        editor.run("edit.goTo", &json!({ "reference": "D1" }))?;
        editor.run("surface.enter", &json!({ "text": formula, "then": "stay" }))?;
        Ok(editor.ask("surface.why", &json!({}))?["value"].take())
    };
    let number = asked("=SVERWEIS(4711;A1:B2;2;FALSCH)")?;
    assert_eq!(number["error"], "#NV");
    assert_eq!(number["why"]["in"], "A1:A2");
    assert_eq!(number["why"]["near"], json!({ "at": "A1", "how": "text" }));
    let spaces = asked("=VERGLEICH(\"Tee\";A1:A2;0)")?;
    assert_eq!(
        spaces["why"]["near"],
        json!({ "at": "A2", "how": "spaces" })
    );
    let nowhere = asked("=SVERWEIS(\"Kaffee\";A1:B2;2;FALSCH)")?;
    assert_eq!(nowhere["why"]["what"], "Kaffee");
    assert_eq!(nowhere["why"]["near"], Value::Null);
    let narrow = asked("=SVERWEIS(\"Tee \";A1:B2;5;FALSCH)")?;
    let wanted = json!({ "kind": "narrow", "at": "A1:B2", "has": 2, "wanted": "5", "rows": false });
    assert_eq!(
        (&narrow["error"], &narrow["why"]),
        (&json!("#BEZUG!"), &wanted)
    );
    Ok(())
}

#[test]
fn an_unknown_word_is_named_with_the_function_that_was_meant() -> Outcome {
    let said = why(&[("B1", "=SUMNE(A1:A3)")])?;
    let meant = json!({ "kind": "function", "name": "SUMNE", "close": "SUMME" });
    assert_eq!(said["why"], meant);
    let said = why(&[("B1", "=WENN(A1=ja;1;2)")])?;
    assert_eq!(said["why"], json!({ "kind": "name", "name": "ja" }));
    Ok(())
}

#[test]
fn a_mean_without_numbers_and_a_typed_error_are_told_apart() -> Outcome {
    let said = why(&[("A1", "Tee"), ("B1", "=MITTELWERT(A1:A3)")])?;
    assert_eq!(said["why"], json!({ "kind": "numberless", "at": "A1:A3" }));
    let said = why(&[("A1", "#NV")])?;
    assert_eq!(said["why"], json!({ "kind": "typed" }));
    assert_eq!(why(&[("A1", "5")])?, Value::Null);
    Ok(())
}

#[test]
fn a_deleted_cell_is_named_as_gone_and_nothing_is_changed_by_asking() -> Outcome {
    let mut editor = filled(&[("A1", "5"), ("C1", "=A1*2")])?;
    editor.run("edit.goTo", &json!({ "reference": "A1" }))?;
    editor.run("home.deleteColumns", &json!({ "cols": "A:A" }))?;
    editor.run("edit.goTo", &json!({ "reference": "B1" }))?;
    let before = editor.view()["revision"].clone();
    let said = editor.ask("surface.why", &json!({}))?["value"].take();
    assert_eq!(said["why"]["kind"], "gone");
    assert_eq!(editor.view()["revision"], before);
    Ok(())
}

#[test]
fn a_cell_on_another_sheet_is_named_with_its_sheet() -> Outcome {
    let mut editor = filled(&[("A1", "=1/B1")])?;
    editor.run("home.insertSheet", &json!({}))?;
    editor.run("edit.goTo", &json!({ "reference": "C2" }))?;
    let formula = json!({ "text": "=Tabelle1!A1+1", "then": "stay" });
    editor.run("surface.enter", &formula)?;
    let said = editor.ask("surface.why", &json!({}))?["value"].take();
    assert_eq!(said["at"], "Tabelle1!A1");
    assert_eq!(said["why"]["at"], "Tabelle1!B1");
    Ok(())
}

fn above(cell: &str, is_value: bool, cells: &[(&str, &str)]) -> Result<Value, String> {
    let mut editor = filled(cells)?;
    editor.run("edit.goTo", &json!({ "reference": cell }))?;
    Ok(editor.run("surface.above", &json!({ "value": is_value }))?["value"].take())
}

#[test]
fn the_cell_above_gives_its_formula_as_it_stands_or_its_value() -> Outcome {
    let cells = [("A1", "2,5"), ("A2", "=SUMME(A1;1)"), ("B1", "Miete")];
    assert_eq!(above("A3", false, &cells)?, "=SUMME(A1;1)");
    assert_eq!(above("A3", true, &cells)?, "3,5");
    assert_eq!(above("B2", false, &cells)?, "Miete");
    assert_eq!(above("B1", false, &cells)?, Value::Null);
    Ok(())
}

#[test]
fn a_hidden_formula_of_a_protected_sheet_is_not_told() -> Outcome {
    let mut editor = filled(&[("A1", "=1+2")])?;
    editor.run("edit.goTo", &json!({ "reference": "A1" }))?;
    let hidden = json!({ "style": { "protection": { "hidden": true } } });
    editor.run("home.formatCells", &hidden)?;
    assert_eq!(editor.view()["cell"]["text"], "=1+2");
    editor.run("review.protectSheet", &json!({}))?;
    let cell = editor.view()["cell"].take();
    assert_eq!([&cell["text"], &cell["shown"]], ["", "3"]);
    editor.run("edit.goTo", &json!({ "reference": "A2" }))?;
    let told = editor.run("surface.above", &json!({}))?;
    assert_eq!(told["value"], "3");
    Ok(())
}
