use office_deck::Editor;
use serde_json::{Value, json};

type Done = Result<(), String>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.pptx");
const KINDS: [&str; 8] = [
    "process",
    "list",
    "cycle",
    "matrix",
    "orgChart",
    "pyramid",
    "gear",
    "hBulletList",
];

fn with_diagram(kind: &str, nodes: &Value) -> Result<(Editor, u64), String> {
    let mut editor = Editor::open("a.pptx", BLANK, None)?;
    let made = editor.run("insert.smartArt", &json!({ "kind": kind }))?;
    editor.run("smartArt.setNodes", &json!({ "nodes": nodes }))?;
    let id = made["value"]["id"].as_u64().ok_or("no diagram")?;
    Ok((editor, id))
}

fn opened_again(editor: &Editor) -> Result<(Editor, u64), String> {
    let mut again = Editor::open("a.pptx", &editor.save("a.pptx")?, None)?;
    let all = again.run("edit.selectAll", &json!({}))?;
    let ids = all["value"]["ids"].as_array().ok_or("nothing there")?;
    let id = ids.last().and_then(Value::as_u64).ok_or("no diagram")?;
    Ok((again, id))
}

fn points(editor: &mut Editor, id: u64) -> Result<Vec<String>, String> {
    let told = editor.run("smartArt.nodes", &json!({ "id": id }))?;
    let nodes = told["value"]["nodes"].as_array().ok_or("no points")?;
    let texts = nodes.iter().filter_map(|node| node["text"].as_str());
    Ok(texts.map(str::to_owned).collect())
}

fn enter(editor: &mut Editor, words: &str) -> Done {
    let found = editor.run("text.find", &json!({ "text": words }))?;
    let shape = found["value"][0]["shape"].clone();
    editor.run("text.edit", &json!({ "id": shape }))?;
    Ok(())
}

fn type_in(editor: &mut Editor, words: &str) -> Done {
    for letter in words.chars() {
        editor.run(office_deck::TYPE, &json!({ "text": letter }))?;
    }
    Ok(())
}

fn flat(texts: &[&str]) -> Value {
    texts
        .iter()
        .map(|text| json!({ "text": text, "level": 0 }))
        .collect()
}

#[test]
fn words_typed_into_a_shape_of_an_opened_diagram_stay_when_a_point_is_added() -> Done {
    for kind in KINDS {
        let (first, _) = with_diagram(kind, &flat(&["Eins", "Zwei", "Drei"]))?;
        let (mut editor, id) = opened_again(&first)?;
        enter(&mut editor, "Zwei")?;
        editor.run("text.selectAll", &json!({}))?;
        type_in(&mut editor, "Mitte")?;
        assert_eq!(
            points(&mut editor, id)?,
            ["Eins", "Mitte", "Drei"],
            "{kind}"
        );
        let (mut editor, id) = opened_again(&editor)?;
        editor.run(
            "smartArt.addNode",
            &json!({ "id": id, "index": 2, "text": "Vier" }),
        )?;
        assert_eq!(
            points(&mut editor, id)?,
            ["Eins", "Mitte", "Drei", "Vier"],
            "{kind}"
        );
    }
    Ok(())
}

#[test]
fn replaced_words_reach_the_points_too() -> Done {
    let (first, _) = with_diagram("process", &flat(&["Eins", "Zwei", "Drei"]))?;
    let (mut editor, id) = opened_again(&first)?;
    editor.run("text.replace", &json!({ "text": "Drei", "with": "Ende" }))?;
    editor.run(
        "smartArt.addNode",
        &json!({ "id": id, "index": 2, "text": "Neu" }),
    )?;
    assert_eq!(points(&mut editor, id)?, ["Eins", "Zwei", "Ende", "Neu"]);
    Ok(())
}

#[test]
fn a_line_more_or_less_in_a_shape_loses_no_words() -> Done {
    let nodes = json!([
        { "text": "Kopf", "level": 0 },
        { "text": "Punkt", "level": 1 },
        { "text": "Fuß", "level": 0 },
    ]);
    for (file, kind) in [
        (false, "hBulletList"),
        (true, "hBulletList"),
        (true, "list"),
    ] {
        let (mut editor, mut id) = with_diagram(kind, &nodes)?;
        if file {
            (editor, id) = opened_again(&editor)?;
        }
        enter(&mut editor, "Punkt")?;
        editor.run("text.insert", &json!({ "text": "\nNoch einer" }))?;
        let told = points(&mut editor, id)?;
        assert_eq!(told, ["Kopf", "Punkt", "Noch einer", "Fuß"], "{kind}");
        enter(&mut editor, "Fuß")?;
        editor.run("text.insert", &json!({ "text": "\nZeile" }))?;
        type_in(&mut editor, "n")?;
        editor.run(
            "smartArt.addNode",
            &json!({ "id": id, "index": 3, "text": "Neu" }),
        )?;
        let told = points(&mut editor, id)?;
        assert_eq!(
            told,
            ["Kopf", "Punkt", "Noch einer", "Fuß\u{b}Zeilen", "Neu"],
            "{kind}"
        );
    }
    Ok(())
}

#[test]
fn typing_in_a_diagram_is_undone_in_one_step_with_its_points() -> Done {
    let (first, _) = with_diagram("process", &flat(&["Eins", "Eins", "Eins"]))?;
    let (mut editor, id) = opened_again(&first)?;
    enter(&mut editor, "Eins")?;
    type_in(&mut editor, " und mehr")?;
    assert_eq!(points(&mut editor, id)?, ["Eins und mehr", "Eins", "Eins"]);
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(points(&mut editor, id)?, ["Eins", "Eins", "Eins"]);
    editor.run("edit.redo", &json!({}))?;
    assert_eq!(points(&mut editor, id)?, ["Eins und mehr", "Eins", "Eins"]);
    Ok(())
}

#[test]
fn the_point_a_person_stands_in_is_told_and_stays_chosen() -> Done {
    let (mut editor, id) = with_diagram("process", &flat(&["Eins", "Zwei", "Drei"]))?;
    let whole = editor.status();
    assert_eq!(whole["diagram"]["point"], Value::Null);
    assert!(whole["diagram"]["place"]["w"].is_number());
    assert_eq!(whole["diagram"]["place"], whole["shape"]["place"]);
    enter(&mut editor, "Zwei")?;
    let told = editor.status()["diagram"].clone();
    assert_eq!(told["place"], whole["diagram"]["place"]);
    assert_eq!((&told["id"], &told["point"]), (&json!(id), &json!(1)));
    let steps = [
        ("smartArt.addNode", json!({ "index": 1, "text": "Neu" }), 2),
        (
            "smartArt.setNodes",
            json!({ "index": 0, "text": "Anfang" }),
            2,
        ),
        ("smartArt.demote", json!({ "index": 2 }), 1),
        ("smartArt.colors", json!({ "colors": "accent2" }), 1),
    ];
    for (command, params, point) in steps {
        editor.run(command, &params)?;
        assert_eq!(
            editor.status()["diagram"]["point"],
            json!(point),
            "{command}"
        );
    }
    editor.run("smartArt.removeNode", &json!({ "index": 1 }))?;
    assert_eq!(editor.status()["diagram"]["point"], Value::Null);
    assert_eq!(editor.status()["shape"]["data"]["id"], json!(id));
    Ok(())
}
