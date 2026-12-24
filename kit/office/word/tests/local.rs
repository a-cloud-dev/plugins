use office_word::Editor;
use serde_json::{Value, json};

type Outcome = Result<(), Box<dyn std::error::Error>>;

const GERMAN: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.docx");
const ENGLISH: &[u8] = include_bytes!("../../../../plugins/office/templates/report-en.docx");
const REPORT: &[u8] = include_bytes!("../../../../plugins/office/templates/report-de.docx");
const COUNTED: &str = "Seite {\\b {\\field{\\*\\fldinst PAGE}{\\fldrslt 1}}} von ";

fn written(editor: &Editor, name: &str) -> Result<String, Box<dyn std::error::Error>> {
    Ok(String::from_utf8(editor.save(name)?)?)
}

fn of_pages() -> Value {
    json!({ "position": "bottom", "align": "center", "format": "x of y" })
}

#[test]
fn a_german_footer_counts_seite_x_von_y_and_is_replaced_and_undone_as_a_whole() -> Outcome {
    let mut editor = Editor::open("a.docx", GERMAN, None)?;
    editor.run("insert.pageNumber", &of_pages())?;
    assert!(written(&editor, "a.rtf")?.contains(COUNTED));
    editor.run(
        "insert.pageNumber",
        &json!({ "position": "bottom", "align": "right" }),
    )?;
    let plain = written(&editor, "a.rtf")?;
    assert!(
        !plain.contains("Seite") && !plain.contains("Page "),
        "{plain}"
    );
    editor.run("edit.undo", &json!({}))?;
    assert!(written(&editor, "a.rtf")?.contains(COUNTED));
    editor.run("edit.undo", &json!({}))?;
    assert!(!written(&editor, "a.rtf")?.contains("Seite"));
    editor.run("edit.redo", &json!({}))?;
    assert!(written(&editor, "a.rtf")?.contains(COUNTED));
    Ok(())
}

#[test]
fn an_english_footer_stays_english() -> Outcome {
    let mut editor = Editor::open("a.docx", ENGLISH, None)?;
    editor.run("insert.removeFooter", &json!({}))?;
    editor.run("insert.pageNumber", &of_pages())?;
    assert!(written(&editor, "a.rtf")?.contains("Page {\\b "));
    Ok(())
}

#[test]
fn the_list_of_figures_finds_german_captions() -> Outcome {
    let mut editor = Editor::open("a.docx", GERMAN, None)?;
    editor.run(
        "references.caption",
        &json!({ "label": "Abbildung", "text": "Hafen" }),
    )?;
    editor.run("references.tableOfFigures", &json!({ "label": "Figure" }))?;
    let text = written(&editor, "a.txt")?;
    assert_eq!(text.matches("Abbildung 1: Hafen").count(), 2, "{text}");
    Ok(())
}

#[test]
fn a_german_cover_names_the_month_in_german() -> Outcome {
    let mut editor = Editor::open("a.docx", GERMAN, None)?;
    editor.run(
        "insert.coverPage",
        &json!({ "title": "Bericht", "subtitle": "Mai", "author": "Ada" }),
    )?;
    let text = written(&editor, "a.txt")?;
    let date = text
        .lines()
        .find(|line| line.contains("20"))
        .unwrap_or_default();
    assert!(!date.contains(','), "{date}");
    assert!(date.contains(". "), "{date}");
    Ok(())
}

#[test]
fn a_reference_finds_german_captions_and_says_where_they_stand() -> Outcome {
    let mut editor = Editor::open("a.docx", GERMAN, None)?;
    editor.run(
        "references.caption",
        &json!({ "label": "Abbildung", "text": "Hafen" }),
    )?;
    editor.run("text.newParagraph", &json!({}))?;
    let to = "label:Abbildung";
    let found = editor.run("insert.crossReference", &json!({ "to": to }))?;
    assert_eq!(found["value"], json!(["Abbildung 1: Hafen"]));
    for show in ["number", "aboveBelow"] {
        let wanted = json!({ "to": to, "target": "Abbildung 1: Hafen", "show": show });
        editor.run("insert.crossReference", &wanted)?;
        editor.run("text.insert", &json!({ "text": " | " }))?;
    }
    editor
        .run("fields.updateAll", &json!({}))
        .or_else(|_| editor.run("references.updateFields", &json!({})))?;
    let text = written(&editor, "a.txt")?;
    assert!(text.contains("Abbildung 1 | oben | "), "{text}");
    Ok(())
}

#[test]
fn a_footer_of_ones_own_keeps_its_words_and_gets_the_number_as_asked() -> Outcome {
    let mut editor = Editor::open("a.docx", REPORT, None)?;
    let before = written(&editor, "a.rtf")?;
    editor.run("insert.pageNumber", &of_pages())?;
    let counted = written(&editor, "a.rtf")?;
    let (_, footer) = counted.split_once("{\\footer").ok_or("no footer")?;
    let (footer, _) = footer.split_once("\\par}").ok_or("no end")?;
    for part in [
        "\\qc",
        "Arbeitsbereich im Pilotbetrieb",
        "Seite ",
        "PAGE}",
        " von ",
        "NUMPAGES",
    ] {
        assert!(footer.contains(part), "{part} in {footer}");
    }
    editor.run(
        "insert.pageNumber",
        &json!({ "position": "bottom", "align": "right" }),
    )?;
    assert_eq!(written(&editor, "a.rtf")?, before);
    editor.run("edit.undo", &json!({}))?;
    assert_eq!(written(&editor, "a.rtf")?, counted);
    editor.run("insert.pageNumber", &of_pages())?;
    assert_eq!(written(&editor, "a.rtf")?, counted);
    let mut left = 2;
    while left > 0 && written(&editor, "a.rtf")? == counted {
        editor.run("edit.undo", &json!({}))?;
        left -= 1;
    }
    assert_eq!(written(&editor, "a.rtf")?, before);
    Ok(())
}

#[test]
fn the_ready_made_tables_are_german_in_a_german_document() -> Outcome {
    for (kind, words) in [
        ("calendar", "M\tD\tM\tD\tF\tS\tS"),
        ("tabular", "Artikel\tBedarf\nBücher\t1\nZeitschriften\t3"),
        ("matrix", "\tSpalte A\tSpalte B\tSpalte C\nZeile 1\t1\t2\t3"),
    ] {
        let mut editor = Editor::open("a.docx", GERMAN, None)?;
        editor.run("table.quick", &json!({ "kind": kind }))?;
        let text = written(&editor, "a.txt")?.replace('\r', "");
        assert!(text.contains(words), "{text}");
        editor.run("edit.undo", &json!({}))?;
        assert_eq!(written(&editor, "a.txt")?.trim(), "");
        let mut editor = Editor::open("a.docx", ENGLISH, None)?;
        editor.run("table.quick", &json!({ "kind": kind }))?;
        assert!(!written(&editor, "a.txt")?.contains(words));
    }
    Ok(())
}
