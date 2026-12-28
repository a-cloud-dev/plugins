use std::collections::BTreeMap;

use office_bridge::Package;
use office_grid::Editor;
use serde_json::{Value, json};

type Outcome<T = ()> = Result<T, Box<dyn std::error::Error>>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");
const NAME: &str = "a.xlsx";
const DOT: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
const DRAWING: &str = "xl/drawings/drawing1.xml";
const ORNAMENT: &str = "<a:extLst><a:ext uri=\"{C183D7F6-B498-43B3-948B-1728B52AA6E4}\"><adec:decorative xmlns:adec=\"http://schemas.microsoft.com/office/drawing/2017/decorative\" val=\"1\"/></a:ext></a:extLst>";
const KINDS: [&str; 3] = ["chart", "image", "shape"];

fn filled() -> Outcome<Editor> {
    let mut editor = Editor::open(NAME, BLANK, None)?;
    for (cell, input) in [("A1", "1"), ("A2", "5"), ("B1", "2"), ("B2", "4")] {
        editor.run("cell.set", &json!({ "cell": cell, "input": input }))?;
    }
    editor.run("selection.set", &json!({ "range": "A1:B2" }))?;
    editor.run("insert.chart", &json!({ "type": "column", "at": "D1" }))?;
    editor.run("insert.shape", &json!({ "kind": "rectangle", "at": "D20" }))?;
    editor.run("insert.picture", &json!({ "base64": DOT, "at": "D30" }))?;
    Ok(editor)
}

fn objects(editor: &mut Editor) -> Vec<Value> {
    let objects = editor.window()["objects"].take();
    objects.as_array().cloned().unwrap_or_default()
}

fn object(editor: &mut Editor, kind: &str) -> Value {
    let mut all = objects(editor).into_iter();
    all.find(|one| one["kind"] == kind).unwrap_or_default()
}

fn describe(editor: &mut Editor, kind: &str, said: &Value) -> Outcome {
    let mut params = said.clone();
    params["kind"] = kind.into();
    params["id"] = object(editor, kind)["id"].take();
    editor.run("object.altText", &params)?;
    Ok(())
}

fn drawing(bytes: &[u8]) -> Outcome<String> {
    let mut package = Package::open(bytes).ok_or("no package")?;
    let text = package.read(DRAWING).ok_or("no drawing")?;
    Ok(String::from_utf8(text)?)
}

fn from_excel() -> Outcome<Vec<u8>> {
    let saved = filled()?.save(NAME)?;
    let text = drawing(&saved)?;
    let mut out = String::new();
    for part in text.split_inclusive("<xdr:cNvPr ") {
        out.push_str(part);
        if part.ends_with("<xdr:cNvPr ") {
            out.push_str("descr=\"Umsatz &amp; &quot;Rest&quot;&#10;2026\" ");
        }
    }
    let package = Package::open(&saved).ok_or("no package")?;
    let changed = BTreeMap::from([(
        DRAWING.to_owned(),
        out.replace("descr=\"\"", "").into_bytes(),
    )]);
    Ok(package.with(&changed).ok_or("not written")?)
}

#[test]
fn what_excel_says_about_an_object_stays_in_the_file() -> Outcome {
    let mut editor = Editor::open(NAME, &from_excel()?, None)?;
    for kind in KINDS {
        let said = &object(&mut editor, kind)["alt"];
        assert_eq!(said["text"], "Umsatz & \"Rest\"\n2026", "{kind}");
    }
    editor.run("cell.set", &json!({ "cell": "A1", "input": "9" }))?;
    let saved = editor.save(NAME)?;
    let text = drawing(&saved)?;
    assert_eq!(
        text.matches("descr=\"Umsatz &amp; &quot;Rest&quot;")
            .count(),
        3,
        "{text}"
    );
    let mut package = Package::open(&saved).ok_or("no package")?;
    let book = String::from_utf8(package.read("xl/workbook.xml").ok_or("no book")?)?;
    assert!(!book.contains("_ac_alt"));
    Ok(())
}

#[test]
fn every_object_is_described_and_undone() -> Outcome {
    for kind in KINDS {
        let mut editor = filled()?;
        describe(&mut editor, kind, &json!({ "text": "Ein <Bild>" }))?;
        assert_eq!(
            object(&mut editor, kind)["alt"]["text"],
            "Ein <Bild>",
            "{kind}"
        );
        let mut again = Editor::open(NAME, &editor.save(NAME)?, None)?;
        assert_eq!(
            object(&mut again, kind)["alt"]["text"],
            "Ein <Bild>",
            "{kind}"
        );
        editor.run("edit.undo", &json!({}))?;
        assert_eq!(object(&mut editor, kind)["alt"]["text"], "", "{kind}");
    }
    Ok(())
}

#[test]
fn an_ornament_stays_one_and_is_not_missing_a_text() -> Outcome {
    for kind in KINDS {
        let mut editor = filled()?;
        describe(&mut editor, kind, &json!({ "text": "weg" }))?;
        describe(&mut editor, kind, &json!({ "decorative": true }))?;
        let saved = editor.save(NAME)?;
        assert!(drawing(&saved)?.contains("adec:decorative"), "{kind}");
        let mut again = Editor::open(NAME, &saved, None)?;
        let said = &object(&mut again, kind)["alt"];
        assert_eq!(*said, json!({ "text": "", "decorative": true }), "{kind}");
        let found = again.run("review.checkAccessibility", &json!({}))?;
        let found = found["value"].as_array().cloned().unwrap_or_default();
        let missing = found
            .iter()
            .filter(|one| one["issue"] == "Missing alternative text");
        assert!(missing.clone().all(|one| one["kind"] != kind), "{kind}");
        assert_eq!(missing.count(), 2, "{kind}");
    }
    let bytes = filled()?.save(NAME)?;
    let text = drawing(&bytes)?;
    assert!(!text.contains(ORNAMENT) && !text.contains("adec:"));
    Ok(())
}

#[test]
fn what_is_missing_says_where_it_is() -> Outcome {
    let mut editor = filled()?;
    editor.run("home.mergeCells", &json!({ "range": "H2:I3" }))?;
    let found = editor.run("review.checkAccessibility", &json!({}))?["value"].take();
    let found = found.as_array().cloned().unwrap_or_default();
    let places: Vec<_> = found
        .iter()
        .filter_map(|one| one["place"].as_str())
        .collect();
    assert_eq!(
        places,
        ["Tabelle1!D1", "Tabelle1!D30", "Tabelle1!D20", "Tabelle1!H2"]
    );
    let names = editor.run("formulas.nameManager", &json!({}))?;
    describe(&mut editor, "chart", &json!({ "text": "Umsatz" }))?;
    assert_eq!(editor.run("formulas.nameManager", &json!({}))?, names);
    Ok(())
}

#[test]
fn a_new_object_does_not_inherit_the_words_of_a_deleted_one() -> Outcome {
    let mut editor = filled()?;
    editor.run("insert.shape", &json!({ "kind": "ellipse", "at": "D40" }))?;
    let last = objects(&mut editor).last().cloned().unwrap_or_default();
    let last = json!({ "kind": "shape", "id": last["id"], "text": "alt" });
    editor.run("object.altText", &last)?;
    editor.run(
        "object.delete",
        &json!({ "kind": "shape", "id": last["id"] }),
    )?;
    editor.run("insert.shape", &json!({ "kind": "ellipse", "at": "D40" }))?;
    assert!(
        objects(&mut editor)
            .iter()
            .all(|one| one["alt"]["text"] == "")
    );
    Ok(())
}

#[test]
fn two_people_describe_what_they_see() -> Outcome {
    let bytes = filled()?.save(NAME)?;
    let mut people = [
        Editor::open(NAME, &bytes, None)?,
        Editor::open(NAME, &bytes, None)?,
    ];
    for person in &mut people {
        person.run("room.start", &json!({}))?;
    }
    let [first, second] = &mut people;
    describe(first, "chart", &json!({ "text": "Umsatz" }))?;
    let mut change = first.run("room.mine", &json!({}))?["value"].take();
    change["own"] = json!(false);
    describe(second, "shape", &json!({ "text": "Kasten" }))?;
    second.run("room.take", &change)?;
    assert_eq!(object(second, "chart")["alt"]["text"], "Umsatz");
    assert_eq!(object(second, "shape")["alt"]["text"], "Kasten");
    Ok(())
}
