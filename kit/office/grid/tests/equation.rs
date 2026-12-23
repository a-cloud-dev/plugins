use office_grid::{Editor, Place, equation};
use serde_json::{Value, json};

type Outcome = Result<(), String>;

const BUDGET: &[u8] = include_bytes!("../../../../plugins/office/templates/budget-de.xlsx");
const ROOTS: &str = r"x = \frac{-b \pm \sqrt{b^2 - 4ac}}{2a}";

fn opened(bytes: &[u8]) -> Result<Editor, String> {
    let mut editor = Editor::open("budget-de.xlsx", bytes, None)?;
    editor.look_at(Place {
        x: 0.0,
        y: 0.0,
        width: 1200.0,
        height: 900.0,
    });
    Ok(editor)
}

fn equations(editor: &mut Editor) -> Vec<Value> {
    let window = editor.window();
    let things = window["objects"].as_array().cloned().unwrap_or_default();
    things
        .into_iter()
        .filter(|thing| thing["shape"] == "Equation")
        .collect()
}

#[test]
fn an_equation_is_laid_out_and_survives_the_file() -> Outcome {
    let mut editor = opened(BUDGET)?;
    editor.run("insert.equation", &json!({ "latex": ROOTS, "at": "D3" }))?;
    let made = equations(&mut editor);
    assert_eq!(made.len(), 1);
    let items = made[0]["math"]["items"].as_array().map_or(0, Vec::len);
    assert!(items > 10, "{items}");
    let saved = editor.save("budget-de.xlsx")?;
    let again = equations(&mut opened(&saved)?);
    assert_eq!(again.len(), 1);
    assert_eq!(again[0]["title"], made[0]["title"]);
    assert!(again[0]["math"]["items"].is_array());
    Ok(())
}

#[test]
fn a_mistake_is_named_with_its_place() {
    let refused = equation::tried(r"x + \\nothing{");
    assert!(refused["error"].is_string());
    assert!(
        equation::tried("a^2")["size"][0]
            .as_f64()
            .is_some_and(|width| width > 0.5)
    );
}
