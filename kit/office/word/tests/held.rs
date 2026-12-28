use office_word::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), Box<dyn std::error::Error>>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.docx");

fn held(editor: &mut Editor) -> Value {
    editor.view()["held"].take()
}

#[test]
fn a_text_box_tells_its_size_and_description_while_one_types_in_it() -> Outcome {
    let mut editor = Editor::open("a.docx", BLANK, None)?;
    assert_eq!(held(&mut editor), Value::Null);
    editor.run("insert.textBox", &json!({}))?;
    editor.run("text.insert", &json!({ "text": "Hallo" }))?;
    let before = held(&mut editor);
    assert!(
        before["size"][0].as_f64().is_some_and(|width| width > 20.0),
        "{before}"
    );
    assert!(
        before["size"][1]
            .as_f64()
            .is_some_and(|height| height > 20.0),
        "{before}"
    );

    editor.run(
        "shape.size",
        &json!({ "height": 90.0, "lockAspect": false }),
    )?;
    editor.run("object.altText", &json!({ "text": "Ein Gruß" }))?;
    let after = held(&mut editor);
    assert_eq!(after["size"], json!([before["size"][0], 90.0]));
    assert_eq!(after["alt"], "Ein Gruß");
    Ok(())
}

#[test]
fn a_chart_tells_its_numbers_and_takes_new_ones() -> Outcome {
    let mut editor = Editor::open("a.docx", BLANK, None)?;
    editor.run("insert.chart", &json!({ "type": "column" }))?;
    let chart = held(&mut editor)["chart"].take();
    assert_eq!(chart["type"], "column");
    assert!(
        chart["series"]
            .as_array()
            .is_some_and(|series| !series.is_empty()),
        "{chart}"
    );

    let data = json!({ "categories": ["Hafen", "Stadt"], "series": [{ "name": "Gäste", "values": [12.0, 7.5] }] });
    editor.run("chart.editData", &json!({ "data": data }))?;
    editor.run("chart.type", &json!({ "type": "bar" }))?;
    editor.run("chart.title", &json!({ "text": "Gäste im Mai" }))?;
    let bytes = editor.save("a.docx")?;
    let chart = held(&mut editor)["chart"].take();
    assert_eq!(chart["type"], "bar");
    assert_eq!(chart["categories"], data["categories"]);
    assert_eq!(chart["series"][0]["values"], data["series"][0]["values"]);

    let mut again = Editor::open("a.docx", &bytes, None)?;
    again.run("caret.right", &json!({ "extend": true }))?;
    let kept = held(&mut again)["chart"].take();
    assert_eq!(kept["title"], "Gäste im Mai");
    assert_eq!(kept["series"][0]["values"], data["series"][0]["values"]);
    Ok(())
}

fn middle(editor: &mut Editor) -> Result<Value, String> {
    let object = editor.view()["object"].take();
    let at = |from: &str, size: &str| {
        let (from, size) = (object[from].as_f64()?, object[size].as_f64()?);
        Some(from + size / 2.0)
    };
    let (x, y) = at("x", "w").zip(at("y", "h")).ok_or("no object")?;
    Ok(json!({ "page": object["page"], "x": x, "y": y, "count": 1 }))
}

#[test]
fn a_press_with_shift_adds_a_second_shape_and_both_become_one_group() -> Outcome {
    let mut editor = Editor::open("a.docx", BLANK, None)?;
    let mut places = Vec::new();
    for preset in ["topLeft", "middleCenter"] {
        editor.run("caret.docEnd", &json!({}))?;
        editor.run("insert.shape", &json!({ "kind": "rectangle" }))?;
        editor.run("arrange.position", &json!({ "preset": preset }))?;
        places.push(middle(&mut editor)?);
    }
    let grey = |editor: &Editor| editor.disabled().to_string().contains("arrange.group");
    editor.run("surface.press", &places[0])?;
    assert!(grey(&editor));
    places[1]["extend"] = json!(true);
    editor.run("surface.press", &places[1])?;
    assert_eq!(editor.view()["also"].as_array().map(Vec::len), Some(1));
    assert!(!grey(&editor));

    editor.run("arrange.group", &json!({}))?;
    assert_eq!(editor.view()["also"], json!([]));
    assert!(!editor.disabled().to_string().contains("arrange.ungroup"));
    let kept = editor.save("a.docx")?;
    assert!(Editor::open("a.docx", &kept, None).is_ok());
    Ok(())
}
