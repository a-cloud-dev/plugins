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

fn texts(editor: &mut Editor) -> Result<Value, String> {
    Ok(editor.ask("surface.texts", &json!({}))?["value"].take())
}

fn cell(editor: &mut Editor, at: &str) -> Result<Value, String> {
    editor.run("edit.goTo", &json!({ "reference": at }))?;
    Ok(editor.view()["cell"].take())
}

#[test]
fn every_text_is_listed_once_with_its_first_cell_and_how_often_it_stands() -> Outcome {
    let cells = [
        ("A1", "Strasse"),
        ("B1", "offen"),
        ("A2", "12"),
        ("B2", "offen"),
        ("A3", "=B1&\"!\""),
        ("B3", "x"),
    ];
    let list = texts(&mut filled(&cells)?)?;
    let once = json!([
        { "cell": "A1", "text": "Strasse", "times": 1, "lang": null },
        { "cell": "B1", "text": "offen", "times": 2, "lang": null },
    ]);
    assert_eq!(list, once);
    Ok(())
}

#[test]
fn a_mended_text_stands_in_all_its_cells_and_one_undo_takes_it_back() -> Outcome {
    let cells = [
        ("A1", "Wie gross?"),
        ("A2", "Wie grossX"),
        ("A3", "Wie gross?"),
    ];
    let mut editor = filled(&cells)?;
    let mend = json!({ "text": "Wie gross?", "to": "Wie groß?" });
    editor.run("surface.mend", &mend)?;
    for (at, text) in [
        ("A1", "Wie groß?"),
        ("A2", "Wie grossX"),
        ("A3", "Wie groß?"),
    ] {
        assert_eq!(cell(&mut editor, at)?["text"], text);
    }
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(cell(&mut editor, "A3")?["text"], "Wie gross?");
    let gone = editor.run("surface.mend", &json!({ "text": "weg", "to": "da" }));
    assert_eq!(
        gone.err().as_deref(),
        Some("the text has changed meanwhile")
    );
    Ok(())
}

#[test]
fn what_was_text_stays_text_whatever_it_begins_with() -> Outcome {
    let mut editor = filled(&[("A1", "'=Sume"), ("A2", "'1. Mai"), ("A3", "Kosten")])?;
    editor.run("surface.mend", &json!({ "text": "=Sume", "to": "=Summe" }))?;
    editor.run("surface.mend", &json!({ "text": "1. Mai", "to": "2. Mai" }))?;
    editor.run(
        "surface.mend",
        &json!({ "text": "Kosten", "to": "Kosten 2026" }),
    )?;
    let list = texts(&mut editor)?;
    let now: Vec<&str> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|text| text["text"].as_str())
        .collect();
    assert_eq!(now, ["=Summe", "2. Mai", "Kosten 2026"]);
    assert_eq!(cell(&mut editor, "A3")?["text"], "Kosten 2026");
    Ok(())
}

#[test]
fn a_mended_heading_of_a_table_is_followed_by_its_formulas() -> Outcome {
    let mut editor = filled(&[("A1", "Betrak"), ("A2", "4"), ("A3", "5")])?;
    editor.run("insert.table", &json!({ "range": "A1:A3", "header": true }))?;
    editor.run("edit.goTo", &json!({ "reference": "C1" }))?;
    let sum = json!({ "text": "=SUMME(Tabelle1[Betrak])", "then": "stay" });
    editor.run("surface.enter", &sum)?;
    editor.run("surface.mend", &json!({ "text": "Betrak", "to": "Betrag" }))?;
    let sum = cell(&mut editor, "C1")?;
    assert_eq!(sum["shown"], "9");
    assert_eq!(sum["text"], "=SUMME(Tabelle1[Betrag])");
    Ok(())
}

#[test]
fn a_table_without_headings_gets_german_ones_in_a_german_workbook() -> Outcome {
    let mut editor = filled(&[("A1", "4"), ("B1", "5"), ("D1", "7")])?;
    let plain = json!({ "range": "A1:B1", "header": false });
    editor.run("insert.table", &plain)?;
    assert_eq!(cell(&mut editor, "A1")?["text"], "Spalte1");
    assert_eq!(cell(&mut editor, "B1")?["text"], "Spalte2");
    editor.run("edit.goTo", &json!({ "reference": "D1" }))?;
    let look = json!({ "style": "TableStyleLight1", "header": false });
    editor.run("home.formatAsTable", &look)?;
    editor.run("edit.goTo", &json!({ "reference": "F1" }))?;
    let sum = json!({ "text": "=SUMME(Tabelle1[Spalte2];Tabelle2[Spalte1])", "then": "stay" });
    editor.run("surface.enter", &sum)?;
    assert_eq!(cell(&mut editor, "F1")?["shown"], "12");
    editor.run("edit.undo", &json!({}))?;
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(cell(&mut editor, "D1")?["text"], "7");
    Ok(())
}

#[test]
fn notes_and_text_boxes_are_listed_too_and_mended_in_their_place() -> Outcome {
    let mut editor = filled(&[("A1", "Termin")])?;
    let note = json!({ "cell": "B2", "text": "Morgen anruffen\nund fragen", "author": "Ada" });
    editor.run("review.newNote", &note)?;
    let talk = json!({ "cell": "B4", "text": "Stimmt dass?", "author": "Ada" });
    editor.run("review.newComment", &talk)?;
    editor.run("insert.textBox", &json!({ "text": "Achtnug" }))?;
    let list = texts(&mut editor)?;
    assert_eq!(list.as_array().map(Vec::len), Some(3));
    assert_eq!(list[1]["note"], true);
    assert_eq!(list[1]["cell"], "B2");
    for (at, to) in [(1, "Morgen anrufen\nund fragen"), (2, "Achtung")] {
        let mut mend = list[at].clone();
        mend["to"] = json!(to);
        editor.run("surface.mend", &mend)?;
        let again = editor.run("surface.mend", &mend);
        assert_eq!(
            again.err().as_deref(),
            Some("the text has changed meanwhile")
        );
        assert_eq!(texts(&mut editor)?[at]["text"], to);
    }
    let notes = editor.remarks();
    assert_eq!(notes[0]["author"], "Ada");
    Ok(())
}

#[test]
fn a_break_inside_a_cell_stays_where_it_is() -> Outcome {
    let mut editor = filled(&[("A1", "Erste Zeile\nzweite Zeille")])?;
    let mend = json!({ "text": "Erste Zeile\nzweite Zeille", "to": "Erste Zeile\nzweite Zeile" });
    editor.run("surface.mend", &mend)?;
    let text = cell(&mut editor, "A1")?["text"].take();
    assert_eq!(text, "Erste Zeile\nzweite Zeile");
    Ok(())
}
