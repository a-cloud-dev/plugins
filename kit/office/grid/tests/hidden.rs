use office_grid::Editor;
use serde_json::json;

type Outcome = Result<(), String>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");

fn guarded() -> Result<Editor, String> {
    let mut editor = Editor::open("blank-de.xlsx", BLANK, None)?;
    editor.speak("de");
    for (cell, text) in [("A1", "0"), ("A2", "=WENN(1=1;17/A1;4242)")] {
        editor.run("edit.goTo", &json!({ "reference": cell }))?;
        editor.run("surface.enter", &json!({ "text": text, "then": "stay" }))?;
    }
    let hidden = json!({ "style": { "protection": { "hidden": true } } });
    editor.run("home.formatCells", &hidden)?;
    editor.run("review.protectSheet", &json!({}))?;
    Ok(editor)
}

#[test]
fn no_way_of_asking_tells_a_hidden_formula() -> Outcome {
    let mut told = Vec::new();
    for (id, params) in [
        ("surface.why", json!({})),
        ("formulas.evaluateFormula", json!({})),
        ("formulas.errorChecking", json!({})),
        ("formulas.showFormulas", json!({})),
        ("formulas.watchWindow", json!({ "add": "A2" })),
        ("formulas.watchWindow", json!({})),
        ("edit.copy", json!({ "html": true })),
    ] {
        let said = guarded()?
            .run(id, &params)
            .map_or_else(|error| error, |value| value.to_string());
        if said.contains("4242") {
            told.push(format!("{id}: {said}"));
        }
    }
    assert_eq!(
        guarded()?.run("surface.why", &json!({}))?["value"],
        json!(null)
    );
    let mut editor = guarded()?;
    let copied = editor.copied(false).to_string();
    let mut shown = guarded()?;
    shown.run("formulas.showFormulas", &json!({}))?;
    for (name, said) in [
        ("copied", copied),
        ("view", shown.view().to_string()),
        ("status", shown.status().to_string()),
    ] {
        if said.contains("4242") {
            told.push(format!("{name}: {said}"));
        }
    }
    assert_eq!(told, Vec::<String>::new());
    Ok(())
}

#[test]
fn from_another_sheet_it_stays_hidden_and_without_protection_it_shows() -> Outcome {
    let mut editor = guarded()?;
    editor.run("formulas.watchWindow", &json!({ "add": "A2" }))?;
    editor.run("home.insertSheet", &json!({}))?;
    let away = editor.run("formulas.watchWindow", &json!({}))?.to_string();
    assert!(!away.contains("4242"), "{away}");
    editor.run("edit.goTo", &json!({ "reference": "Tabelle1!A2" }))?;
    editor.run("review.unprotectSheet", &json!({}))?;
    for id in ["formulas.watchWindow", "formulas.evaluateFormula"] {
        let said = editor.run(id, &json!({}))?.to_string();
        assert!(said.contains("4242"), "{id}: {said}");
    }
    Ok(())
}
