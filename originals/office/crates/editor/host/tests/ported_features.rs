mod docx_common;
use acloud_editor::{DocumentEditor, Editor};
use docx_common::*;
use serde_json::json;

fn open(name: &str) -> Result<(DocumentEditor, Vec<u8>), acloud_editor::EditorError> {
    let bytes = corpus(name)?;
    Ok((DocumentEditor::open(name, &bytes)?, bytes))
}

fn table_borders(xml: &str) -> String {
    xml.split("<w:tblBorders>")
        .nth(1)
        .and_then(|b| b.split("</w:tblBorders>").next())
        .unwrap_or_default()
        .to_owned()
}

fn side(borders: &str, name: &str) -> String {
    borders
        .split(&format!("<w:{name} "))
        .nth(1)
        .and_then(|b| b.split("/>").next())
        .unwrap_or_default()
        .to_owned()
}

#[test]
fn table_borders_change_only_the_requested_side_and_none_removes_them() -> Check {
    let (mut e, bytes) = open("lo-report.docx")?;
    let table = e.outline().iter().position(|s| s.starts_with("<table"));
    let table = table.ok_or(acloud_editor::EditorError::Open("no table".into()))?;
    e.run(
        "caret.set",
        json!({"pos": {"story": "body", "path": [table, 0, 0, 0], "off": 0}}),
    )?;
    e.run(
        "table.borders",
        json!({"kind": "all", "width": 0.5, "color": "000000"}),
    )?;
    e.run(
        "table.borders",
        json!({"kind": "top", "width": 3, "color": "FF0000"}),
    )?;
    let borders = table_borders(inner(&saved(&mut e, &bytes)?["word/document.xml"]));
    let top = side(&borders, "top");
    assert!(
        top.contains(r#"w:sz="24""#) && top.contains("FF0000"),
        "{borders}"
    );
    let bottom = side(&borders, "bottom");
    assert!(
        bottom.contains(r#"w:sz="4""#) && !bottom.contains("FF0000"),
        "{borders}"
    );
    e.run("table.borders", json!({"kind": "none"}))?;
    let borders = table_borders(inner(&saved(&mut e, &bytes)?["word/document.xml"]));
    for name in ["top", "bottom", "left", "right"] {
        let each = side(&borders, name);
        assert!(
            each.is_empty() || each.contains(r#"w:val="nil""#),
            "{name}: {borders}"
        );
    }
    Ok(())
}

#[test]
fn a_new_list_keeps_its_start_value_and_a_restart_makes_a_separate_list() -> Check {
    let (mut e, bytes) = open("doc-default.docx")?;
    caret(&mut e, &[0], 0)?;
    e.run("text.insert", json!({"text": "five"}))?;
    e.run("para.numbering", json!({}))?;
    e.run("para.setNumberingValue", json!({"value": 5}))?;
    e.run("text.newParagraph", json!({}))?;
    e.run("text.insert", json!({"text": "six"}))?;
    e.run("text.newParagraph", json!({}))?;
    e.run("text.insert", json!({"text": "one again"}))?;
    e.run("para.restartNumbering", json!({}))?;
    let saved = saved(&mut e, &bytes)?;
    let body = inner(&saved["word/document.xml"]);
    let ids: Vec<&str> = body
        .split("<w:numId w:val=\"")
        .skip(1)
        .filter_map(|s| s.split('"').next())
        .collect();
    assert_eq!(ids.len(), 3, "{ids:?}");
    assert_eq!(ids[0], ids[1], "consecutive items form one list");
    assert_ne!(ids[1], ids[2], "a restart is a different list");
    let numbering = &saved["word/numbering.xml"];
    assert!(
        numbering.contains(r#"<w:startOverride w:val="5"/>"#),
        "{numbering}"
    );
    Ok(())
}

#[test]
fn a_picture_can_be_floated_given_a_side_and_put_back_inline() -> Check {
    let (mut e, bytes) = open("having-images.docx")?;
    let outline = e.outline();
    let at = outline
        .iter()
        .position(|s| s.contains('\u{fffc}'))
        .unwrap_or(0);
    let pos = |off: usize| json!({"story": "body", "path": [at], "off": off});
    e.run("select.range", json!({"anchor": pos(0), "focus": pos(1)}))?;
    let before = inner(&saved(&mut e, &bytes)?["word/document.xml"])
        .matches("<wp:inline")
        .count();
    assert!(before > 0);
    e.run("arrange.wrap", json!({"wrap": "square"}))?;
    e.run("arrange.wrapText", json!({"side": "left"}))?;
    let floated = saved(&mut e, &bytes)?;
    let xml = inner(&floated["word/document.xml"]);
    assert!(xml.contains(r#"<wp:wrapSquare wrapText="left""#), "{xml}");
    assert_eq!(xml.matches("<wp:inline").count(), before - 1);
    e.run("arrange.wrap", json!({"wrap": "topAndBottom"}))?;
    let broken = saved(&mut e, &bytes)?;
    assert!(inner(&broken["word/document.xml"]).contains("<wp:wrapTopAndBottom"));
    e.run("arrange.wrap", json!({"wrap": "inline"}))?;
    let back = saved(&mut e, &bytes)?;
    let xml = inner(&back["word/document.xml"]);
    assert_eq!(xml.matches("<wp:inline").count(), before);
    assert!(!xml.contains("<wp:anchor"));
    Ok(())
}

fn story(parts: &std::collections::BTreeMap<String, String>, prefix: &str) -> Vec<String> {
    parts
        .iter()
        .filter(|(n, _)| n.starts_with(prefix) && n.ends_with(".xml"))
        .map(|(_, v)| inner(v).to_owned())
        .collect()
}

#[test]
fn headers_and_footers_are_created_with_page_numbers_edited_and_removed() -> Check {
    let (mut e, bytes) = open("doc-default.docx")?;
    assert!(story(&parts(&bytes)?, "word/header").is_empty());
    caret(&mut e, &[0], 0)?;
    e.run("insert.createHeader", json!({}))?;
    e.run("text.insert", json!({"text": "Top text "}))?;
    e.run("insert.closeHeader", json!({}))?;
    e.run(
        "insert.pageNumber",
        json!({"position": "bottom", "align": "center"}),
    )?;
    let saved_once = saved(&mut e, &bytes)?;
    let headers = story(&saved_once, "word/header");
    let footers = story(&saved_once, "word/footer");
    assert_eq!(headers.len(), 1);
    assert!(
        headers[0].contains("Top text "),
        "the trailing space survives"
    );
    assert_eq!(footers.len(), 1);
    assert!(footers[0].contains(" PAGE "), "{}", footers[0]);
    assert!(inner(&saved_once["word/document.xml"]).contains("<w:headerReference"));

    e.run("insert.editHeader", json!({}))?;
    e.run("select.all", json!({}))?;
    e.run("text.insert", json!({"text": "Changed"}))?;
    e.run("insert.closeHeader", json!({}))?;
    let edited = saved(&mut e, &bytes)?;
    let headers = story(&edited, "word/header");
    assert!(headers[0].contains("Changed") && !headers[0].contains("Top text"));

    e.run("insert.removeHeader", json!({}))?;
    e.run("insert.removeFooter", json!({}))?;
    let removed = saved(&mut e, &bytes)?;
    let body = inner(&removed["word/document.xml"]);
    assert!(!body.contains("<w:headerReference") && !body.contains("<w:footerReference"));
    Ok(())
}

#[test]
fn a_page_break_is_saved_as_a_page_break_run_and_reopens_as_one() -> Check {
    let (mut e, bytes) = open("doc-default.docx")?;
    caret(&mut e, &[0], 0)?;
    e.run("text.insert", json!({"text": "before"}))?;
    e.run("text.pageBreak", json!({}))?;
    e.run("text.insert", json!({"text": "after"}))?;
    let saved = saved(&mut e, &bytes)?;
    let body = inner(&saved["word/document.xml"]);
    assert!(body.contains(r#"<w:br w:type="page"/>"#), "{body}");
    let packed = acloud_editor::merge_package(&bytes, &e.save("docx")?)?;
    let again = DocumentEditor::open("again.docx", &packed)?;
    let text = again.outline().join("|");
    assert!(text.contains("before") && text.contains("after"), "{text}");
    Ok(())
}
