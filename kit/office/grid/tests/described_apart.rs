use std::collections::BTreeMap;

use office_bridge::Package;
use office_grid::Editor;
use serde_json::{Value, json};

type Outcome<T = ()> = Result<T, Box<dyn std::error::Error>>;

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");
const NAME: &str = "a.xlsx";
const DRAWING: &str = "xl/drawings/drawing1.xml";

fn filled() -> Outcome<Editor> {
    let mut editor = Editor::open(NAME, BLANK, None)?;
    for (cell, input) in [("A1", "1"), ("A2", "5"), ("B1", "2"), ("B2", "4")] {
        editor.run("cell.set", &json!({ "cell": cell, "input": input }))?;
    }
    drawn(&mut editor)?;
    Ok(editor)
}

fn drawn(editor: &mut Editor) -> Outcome {
    editor.run("selection.set", &json!({ "range": "A1:B2" }))?;
    editor.run("insert.chart", &json!({ "type": "column", "at": "D1" }))?;
    editor.run(
        "insert.shape",
        &json!({ "kind": "rectangle", "at": "D1", "text": "" }),
    )?;
    Ok(())
}

fn on(editor: &mut Editor, sheet: &str) -> Outcome<Vec<Value>> {
    editor.run("sheet.activate", &json!({ "sheet": sheet }))?;
    let objects = editor.window()["objects"].take();
    Ok(objects.as_array().cloned().unwrap_or_default())
}

fn describe(editor: &mut Editor, sheet: &str, kind: &str, text: &str) -> Outcome {
    let all = on(editor, sheet)?;
    let one = all.iter().find(|one| one["kind"] == kind).ok_or("none")?;
    let params = json!({ "kind": kind, "id": one["id"], "text": text });
    editor.run("object.altText", &params)?;
    Ok(())
}

fn said(editor: &mut Editor, sheet: &str) -> Outcome<BTreeMap<String, String>> {
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    let all = on(editor, sheet)?;
    let pair = |one: &Value| (text(&one["kind"]), text(&one["alt"]["text"]));
    Ok(all.iter().map(pair).collect())
}

fn words(chart: &str, shape: &str) -> BTreeMap<String, String> {
    let pairs = [("chart", chart), ("shape", shape)];
    pairs.map(|(kind, text)| (kind.into(), text.into())).into()
}

fn both(editor: &mut Editor, sheets: [(&str, BTreeMap<String, String>); 2]) -> Outcome {
    let mut again = Editor::open(NAME, &editor.save(NAME)?, None)?;
    for (sheet, expected) in sheets {
        assert_eq!(said(editor, sheet)?, expected, "{sheet}");
        assert_eq!(said(&mut again, sheet)?, expected, "{sheet} in the file");
    }
    Ok(())
}

fn copied() -> Outcome<Editor> {
    let mut editor = filled()?;
    describe(&mut editor, "Tabelle1", "chart", "Umsatz")?;
    describe(&mut editor, "Tabelle1", "shape", "Kasten")?;
    editor.run("sheet.move", &json!({ "to": 1, "copy": true }))?;
    Ok(editor)
}

fn foreign(change: impl Fn(&str) -> String) -> Outcome<Editor> {
    let mut editor = filled()?;
    describe(&mut editor, "Tabelle1", "chart", "Umsatz")?;
    describe(&mut editor, "Tabelle1", "shape", "Kasten")?;
    let saved = editor.save(NAME)?;
    let mut package = Package::open(&saved).ok_or("no package")?;
    let text = String::from_utf8(package.read(DRAWING).ok_or("no drawing")?)?;
    let after = change(&text);
    assert_ne!(after, text);
    let changed = BTreeMap::from([(DRAWING.to_owned(), after.into_bytes())]);
    let file = package.with(&changed).ok_or("not written")?;
    Ok(Editor::open(NAME, &file, None)?)
}

#[test]
fn charts_and_shapes_on_two_sheets_keep_their_own_words() -> Outcome {
    let mut editor = filled()?;
    editor.run("home.insertSheet", &json!({ "name": "Zwei" }))?;
    drawn(&mut editor)?;
    describe(&mut editor, "Tabelle1", "chart", "Umsatz")?;
    describe(&mut editor, "Zwei", "chart", "Kosten")?;
    describe(&mut editor, "Tabelle1", "shape", "Kasten")?;
    describe(&mut editor, "Zwei", "shape", "Pfeil")?;
    let (first, second) = (words("Umsatz", "Kasten"), words("Kosten", "Pfeil"));
    both(&mut editor, [("Tabelle1", first), ("Zwei", second)])
}

#[test]
fn a_copied_sheet_brings_the_words_and_then_has_its_own() -> Outcome {
    let mut editor = copied()?;
    let same = words("Umsatz", "Kasten");
    let copy = "Tabelle1 (2)";
    both(&mut editor, [("Tabelle1", same.clone()), (copy, same)])?;
    describe(&mut editor, copy, "chart", "Kosten")?;
    let sheets = [
        ("Tabelle1", words("Umsatz", "Kasten")),
        (copy, words("Kosten", "Kasten")),
    ];
    both(&mut editor, sheets)?;
    editor.run("edit.undo", &json!({}))?;
    editor.run("edit.undo", &json!({}))?;
    assert!(
        editor
            .run("sheet.activate", &json!({ "sheet": copy }))
            .is_err()
    );
    assert_eq!(said(&mut editor, "Tabelle1")?, words("Umsatz", "Kasten"));
    Ok(())
}

#[test]
fn deleting_the_copy_of_a_chart_leaves_the_words_of_the_first() -> Outcome {
    let mut editor = copied()?;
    let copy = "Tabelle1 (2)";
    let all = on(&mut editor, copy)?;
    let chart = all
        .iter()
        .find(|one| one["kind"] == "chart")
        .ok_or("none")?;
    let chart = json!({ "kind": "chart", "id": chart["id"] });
    editor.run("object.delete", &chart)?;
    let left = BTreeMap::from([("shape".to_owned(), "Kasten".to_owned())]);
    let sheets = [("Tabelle1", words("Umsatz", "Kasten")), (copy, left)];
    both(&mut editor, sheets)
}

#[test]
fn a_foreign_file_may_give_a_chart_and_a_shape_the_same_number() -> Outcome {
    let mut editor = foreign(|text| {
        let parts = text.split("<xdr:cNvPr id=\"");
        let same = |(at, part): (usize, &str)| match part.split_once('"') {
            Some((_, rest)) if at > 0 => format!("<xdr:cNvPr id=\"2\"{rest}"),
            _ => part.to_owned(),
        };
        parts.enumerate().map(same).collect()
    })?;
    assert_eq!(said(&mut editor, "Tabelle1")?, words("Umsatz", "Kasten"));
    describe(&mut editor, "Tabelle1", "shape", "Rahmen")?;
    let mut again = Editor::open(NAME, &editor.save(NAME)?, None)?;
    assert_eq!(said(&mut again, "Tabelle1")?, words("Umsatz", "Rahmen"));
    Ok(())
}

#[test]
fn the_words_of_a_group_do_not_go_to_the_shape_beside_it() -> Outcome {
    let mut editor = foreign(|text| {
        let at = text
            .rfind("<xdr:twoCellAnchor")
            .or(text.rfind("<xdr:oneCellAnchor"));
        let (before, shape) = text.split_at(at.unwrap_or_default());
        let end = shape.find("Anchor>").map_or(shape.len(), |_| {
            shape.rfind("</xdr:wsDr>").unwrap_or(shape.len())
        });
        let (shape, rest) = shape.split_at(end);
        let head = "<xdr:grpSp><xdr:nvGrpSpPr><xdr:cNvPr id=\"9\" name=\"G\" descr=\"Gruppe\"/><xdr:cNvGrpSpPr/></xdr:nvGrpSpPr><xdr:grpSpPr/><xdr:sp ";
        let group =
            shape
                .replacen("<xdr:sp ", head, 1)
                .replacen("</xdr:sp>", "</xdr:sp></xdr:grpSp>", 1);
        format!("{before}{group}{shape}{rest}")
    })?;
    assert_eq!(said(&mut editor, "Tabelle1")?, words("Umsatz", "Kasten"));
    Ok(())
}

#[test]
fn a_connector_keeps_its_words() -> Outcome {
    let mut editor = foreign(|text| {
        text.replace("<xdr:sp ", "<xdr:cxnSp ")
            .replace("</xdr:sp>", "</xdr:cxnSp>")
            .replace("xdr:nvSpPr", "xdr:nvCxnSpPr")
            .replace("xdr:cNvSpPr", "xdr:cNvCxnSpPr")
    })?;
    assert_eq!(said(&mut editor, "Tabelle1")?, words("Umsatz", "Kasten"));
    Ok(())
}

#[test]
fn two_people_who_draw_at_once_keep_their_own_words() -> Outcome {
    let bytes = filled()?.save(NAME)?;
    let mut people = [
        Editor::open(NAME, &bytes, None)?,
        Editor::open(NAME, &bytes, None)?,
    ];
    for person in &mut people {
        person.run("room.start", &json!({}))?;
    }
    for (person, text) in people.iter_mut().zip(["Eins", "Zwei"]) {
        let shape = json!({ "kind": "ellipse", "at": "D40", "text": "" });
        person.run("insert.shape", &shape)?;
        let last = on(person, "Tabelle1")?.pop().unwrap_or_default();
        let params = json!({ "kind": "shape", "id": last["id"], "text": text });
        person.run("object.altText", &params)?;
    }
    let [first, second] = &mut people;
    let mut change = first.run("room.mine", &json!({}))?["value"].take();
    change["own"] = json!(false);
    second.run("room.take", &change)?;
    let words = on(second, "Tabelle1")?;
    let mut words: Vec<_> = words
        .iter()
        .map(|one| one["alt"]["text"].as_str())
        .collect();
    words.sort_unstable();
    assert_eq!(words, [Some(""), Some(""), Some("Eins"), Some("Zwei")]);
    Ok(())
}

#[test]
fn other_programs_write_the_same_words_in_another_way() -> Outcome {
    let bare = |text: &str| text.replace("<xdr:sp macro=\"\" textlink=\"\">", "<xdr:sp>");
    let unnamed = |text: &str| {
        let text = text.replace("<xdr:", "<").replace("</xdr:", "</");
        text.replace("xmlns:xdr=", "xmlns=")
    };
    let renamed = |text: &str| {
        let text = text.replace("<xdr:", "<x:").replace("</xdr:", "</x:");
        text.replace("xmlns:xdr=", "xmlns:x=")
    };
    let ways: [&dyn Fn(&str) -> String; 3] = [&bare, &unnamed, &renamed];
    for (at, way) in ways.into_iter().enumerate() {
        let mut editor = foreign(way)?;
        let expected = words("Umsatz", "Kasten");
        assert_eq!(said(&mut editor, "Tabelle1")?, expected, "{at}");
        let mut again = Editor::open(NAME, &editor.save(NAME)?, None)?;
        assert_eq!(said(&mut again, "Tabelle1")?, expected, "{at} in the file");
    }
    Ok(())
}
