use std::collections::BTreeSet;

use serde_json::{Value, json};

use crate::Editor;

type Done<T = ()> = Result<T, String>;

const BOOK: &[u8] = include_bytes!("../../../../plugins/office/templates/budget-de.xlsx");
const COMMANDS: &str = include_str!("../tests/round.json");
const NAME: &str = "a.xlsx";
const DOT: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";
const ROWS: [[&str; 3]; 5] = [
    ["Name", "Menge", "Preis"],
    ["Eins", "10", "1.5"],
    ["Zwei", "20", "2.5"],
    ["Drei", "30", "3.5"],
    ["Eins", "40", "4.5"],
];
const PIXEL: f64 = 0.6;
const CHANCE: [&str; 2] = ["Iterated.hash", "Iterated.salt"];

fn near(one: &Value, other: &Value) -> bool {
    let both = one.as_f64().zip(other.as_f64());
    one == other || both.is_some_and(|(one, other)| (one - other).abs() < PIXEL)
}

fn differ(one: &Value, other: &Value, at: &str, found: &mut BTreeSet<String>) {
    match (one, other) {
        (Value::Object(first), Value::Object(second)) => {
            let added = second.keys().filter(|key| !first.contains_key(*key));
            for key in first.keys().chain(added) {
                differ(&one[key], &other[key], &format!("{at}.{key}"), found);
            }
        }
        (Value::Array(first), Value::Array(second)) if first.len() == second.len() => {
            for (one, other) in first.iter().zip(second) {
                differ(one, other, at, found);
            }
        }
        _ if !near(one, other) => {
            found.insert(at.to_owned());
        }
        _ => {}
    }
}

fn differences(one: &Value, other: &Value) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    differ(one, other, "", &mut found);
    found
}

fn is_known(place: &str, known: &Value) -> bool {
    let known = known.as_array().into_iter().flatten();
    known
        .filter_map(Value::as_str)
        .any(|part| format!("{place}.").contains(&format!(".{part}.")))
}

fn dressed(value: &mut Value, styles: &Value) {
    match value {
        Value::Object(all) => {
            for (key, one) in all.iter_mut() {
                match one.as_u64().and_then(|at| usize::try_from(at).ok()) {
                    Some(at) if key == "style" => *one = styles[at].clone(),
                    _ => dressed(one, styles),
                }
            }
        }
        Value::Array(all) => all.iter_mut().for_each(|one| dressed(one, styles)),
        _ => {}
    }
}

fn book(editor: &Editor) -> Done<Value> {
    let mut all =
        serde_json::to_value(&editor.document()?.wb).map_err(|error| error.to_string())?;
    let styles = all["styles"]["styles"].take();
    dressed(&mut all["sheets"], &styles);
    Ok(all)
}

fn reopened(editor: &Editor) -> Done<Editor> {
    Editor::open(NAME, &editor.save(NAME)?, None)
}

fn made(kind: &str) -> Done<Editor> {
    let mut editor = Editor::open(NAME, BOOK, None)?;
    editor.run("home.insertSheet", &json!({ "before": 1 }))?;
    for (row, texts) in ROWS.iter().enumerate() {
        for (column, text) in ["A", "B", "C"].iter().zip(texts) {
            let cell = format!("{column}{}", row + 1);
            editor.run("cell.set", &json!({ "cell": cell, "input": text }))?;
        }
    }
    editor.run("selection.set", &json!({ "range": "A1:C5" }))?;
    let (id, params) = match kind {
        "inner" => ("selection.set", json!({ "range": "B3" })),
        "chart" => ("insert.chart", json!({ "type": "column" })),
        "picture" => (
            "insert.picture",
            json!({ "base64": DOT, "mime": "image/png" }),
        ),
        "shape" => ("insert.shape", json!({ "kind": "rectangle" })),
        "box" => ("insert.textBox", json!({ "text": "Hallo" })),
        "table" => ("insert.table", json!({ "range": "A1:C5", "header": true })),
        "pivot" => ("insert.pivotTable", json!({ "source": "A1:C5" })),
        _ => return Ok(editor),
    };
    editor.run(id, &params)?;
    if kind == "pivot" {
        for (field, area) in [("Name", "rows"), ("Menge", "values")] {
            editor.run("pivot.addField", &json!({ "field": field, "area": area }))?;
        }
    }
    Ok(editor)
}

fn again(kind: &str) -> Done<Editor> {
    let first = made(kind)?;
    let mut editor = reopened(&first)?;
    let sheet = first.document()?.sheet_index();
    editor.run("sheet.activate", &json!({ "sheet": sheet }))?;
    let range = match kind {
        "inner" => "B3",
        "pivot" => "A3",
        _ => "A1:C5",
    };
    editor.run("selection.set", &json!({ "range": range }))?;
    Ok(editor)
}

fn run(editor: &mut Editor, kind: &str, id: &str, params: &Value) -> Done {
    let (list, word) = match kind {
        "chart" => ("charts", "chart"),
        "picture" => ("images", "image"),
        _ => ("shapes", "shape"),
    };
    let sheet = editor.document()?.sheet_index();
    let mut params = params.clone();
    if let Some(held) = book(editor)?["sheets"][sheet][list].get(0) {
        params["id"] = held["id"].clone();
        params["kind"] = json!(word);
        params[word] = held["id"].clone();
    }
    editor
        .run(id, &params)
        .map(drop)
        .map_err(|error| format!("{kind} {id} {params}: {error}"))
}

fn faults(kind: &str, command: &Value, derived: &Value) -> Done<Vec<String>> {
    let (id, params) = (command[0].as_str().unwrap_or_default(), &command[1]);
    let mut editor = made(kind)?;
    let before = book(&editor)?;
    run(&mut editor, kind, id, params)?;
    let after = book(&editor)?;
    let kept = book(&reopened(&editor)?)?;
    let mut later = again(kind)?;
    run(&mut later, kind, id, params)?;
    let later = book(&reopened(&later)?)?;
    let is_open = |place: &String| !is_known(place, derived) && !is_known(place, &command[2]);
    let lost: Vec<_> = differences(&after, &kept)
        .into_iter()
        .filter(is_open)
        .collect();
    let other: Vec<_> = differences(&kept, &later)
        .into_iter()
        .filter(|place| !CHANCE.iter().any(|part| place.ends_with(part)))
        .collect();
    let mut faults = Vec::new();
    if before == after {
        faults.push(format!("{kind} {id} {params} does nothing"));
    }
    if !lost.is_empty() {
        faults.push(format!("{kind} {id} {params} is not in the file: {lost:?}"));
    }
    if !other.is_empty() {
        faults.push(format!(
            "{kind} {id} {params} differs in a file opened again: {other:?}"
        ));
    }
    Ok(faults)
}

#[test]
fn what_every_command_does_is_in_the_file_when_it_opens_again() -> Done {
    let mut all: Value = serde_json::from_str(COMMANDS).map_err(|error| error.to_string())?;
    let derived = all["derived"].take();
    let mut found = Vec::new();
    for (kind, commands) in all.as_object().into_iter().flatten() {
        for command in commands.as_array().into_iter().flatten() {
            found.extend(faults(kind, command, &derived[kind])?);
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
    Ok(())
}
