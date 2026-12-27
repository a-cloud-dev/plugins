use std::io::{Cursor, Read};

use serde_json::{Value, json};

use super::{BLANK, Done, Table};

const LINES: [&str; 3] = ["Miete im Mai", "Miete im Juni", "Strom im Juli"];

fn written() -> Result<Table, String> {
    let mut table = Table::with(BLANK, 2)?;
    for (at, line) in LINES.iter().enumerate() {
        if at > 0 {
            table.run(0, "text.newParagraph", json!({}))?;
        }
        table.write(0, line)?;
    }
    table.agree()?;
    Ok(table)
}

fn body(bytes: &[u8]) -> Result<String, Box<dyn std::error::Error>> {
    let mut text = String::new();
    let mut parts = zip::ZipArchive::new(Cursor::new(bytes))?;
    parts
        .by_name("word/document.xml")?
        .read_to_string(&mut text)?;
    Ok(text)
}

fn commented(table: &mut Table) -> Result<String, String> {
    let bytes = table.people[0].save("shared.docx")?;
    let text = body(&bytes).map_err(|error| error.to_string())?;
    let inner = text
        .split("<w:commentRangeStart")
        .nth(1)
        .ok_or("no start")?;
    let inner = inner.split("<w:commentRangeEnd").next().unwrap_or_default();
    let words = inner.split("<w:t").skip(1);
    Ok(words
        .filter_map(|word| word.split_once('>')?.1.split_once('<'))
        .map(|(word, _)| word)
        .collect())
}

fn held(table: &mut Table) -> Result<Value, String> {
    table.run(0, "surface.held", json!({}))
}

#[test]
fn a_comment_goes_to_the_words_where_it_was_begun() -> Done {
    let mut table = written()?;
    table.find(0, "Juni")?;
    let begun = table.run(0, "surface.hold", json!({}))?;
    assert_eq!(begun["marks"].as_array().map(Vec::len), Some(1), "{begun}");
    table.run(1, "caret.docStart", json!({}))?;
    table.write(1, "Kosten: ")?;
    table.run(1, "text.newParagraph", json!({}))?;
    table.agree()?;
    table.find(0, "Strom")?;
    assert_eq!(held(&mut table)?["gone"], false);
    table.run(0, "surface.remark", json!({ "text": "Stimmt das?" }))?;
    assert_eq!(commented(&mut table)?, "Juni");
    assert_eq!(held(&mut table)?, Value::Null);
    table.run(0, "edit.undo", json!({}))?;
    assert_eq!(table.run(0, "review.comments", json!({}))?, json!([]));
    Ok(())
}

#[test]
fn a_comment_with_nothing_marked_goes_to_the_word_at_the_caret() -> Done {
    let mut table = written()?;
    table.find(0, "Juni")?;
    table.run(0, "caret.left", json!({}))?;
    table.run(0, "caret.right", json!({}))?;
    table.run(0, "surface.hold", json!({}))?;
    table.find(0, "Strom")?;
    table.run(0, "surface.remark", json!({ "text": "Stimmt das?" }))?;
    assert_eq!(commented(&mut table)?, "Juni");
    Ok(())
}

#[test]
fn a_comment_whose_words_are_deleted_meanwhile_is_not_put_on_others() -> Done {
    let mut table = written()?;
    table.find(0, "Miete im Juni")?;
    table.run(0, "surface.hold", json!({}))?;
    table.find(1, "Miete im Juni")?;
    table.run(1, "text.delete", json!({}))?;
    table.run(1, "text.delete", json!({}))?;
    table.agree()?;
    assert_eq!(held(&mut table)?["gone"], true);
    let sent = table.run(0, "surface.remark", json!({ "text": "Stimmt das?" }));
    assert!(sent.is_err_and(|why| why.contains("commented on")));
    table.run(1, "edit.undo", json!({}))?;
    table.run(1, "edit.undo", json!({}))?;
    table.agree()?;
    assert_eq!(held(&mut table)?["gone"], false);
    Ok(())
}

#[test]
fn a_comment_on_a_row_that_is_deleted_does_not_slip_to_the_next_row() -> Done {
    let mut table = Table::with(BLANK, 2)?;
    table.run(0, "insert.table", json!({ "rows": 3, "cols": 1 }))?;
    for line in LINES {
        table.write(0, line)?;
        table.run(0, "caret.down", json!({}))?;
    }
    table.agree()?;
    table.find(0, "Miete im Juni")?;
    table.run(0, "surface.hold", json!({}))?;
    table.find(1, "Miete im Juni")?;
    table.run(1, "table.deleteRow", json!({}))?;
    table.agree()?;
    assert_eq!(held(&mut table)?["gone"], true);
    Ok(())
}
