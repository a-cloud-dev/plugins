use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use office_word::Editor;
use serde_json::{Value, json};

use super::{BLANK, Done, Table};

const FOUR: &[u8] = include_bytes!("../four.png");

fn comments(editor: &mut Editor) -> Result<Vec<String>, String> {
    let list = editor.run("review.comments", &json!({}))?["value"].take();
    let list = list.as_array().cloned().unwrap_or_default();
    let of = |id: &Value| list.iter().find(|one| one["id"] == *id);
    let mut all: Vec<_> = list
        .iter()
        .map(|one| {
            let text = one["text"].as_str().unwrap_or_default();
            match of(&one["parent"]) {
                Some(first) => format!("{text} on {}", first["text"].as_str().unwrap_or("?")),
                None if one["anchor"].is_null() => format!("{text} nowhere"),
                None => text.to_owned(),
            }
        })
        .collect();
    all.sort();
    Ok(all)
}

fn heard(table: &mut Table, order: [usize; 2]) -> Result<Vec<Editor>, String> {
    for who in order {
        table.tell(who)?;
    }
    table.agree()?;
    let mut all = Vec::new();
    for person in &mut table.people {
        all.push(Editor::open(
            "shared.docx",
            &person.save("shared.docx")?,
            None,
        )?);
    }
    all.append(&mut table.people);
    Ok(all)
}

fn begun() -> Result<Table, String> {
    let mut table = Table::with(BLANK, 2)?;
    table.write(0, "Miete im Mai")?;
    table.agree()?;
    Ok(table)
}

#[test]
fn both_comments_on_the_same_words_stay_and_keep_their_place() -> Done {
    for order in [[0, 1], [1, 0]] {
        let mut table = begun()?;
        for (who, text) in [(0, "Zu hoch"), (1, "Zu niedrig")] {
            table.find(who, "Miete")?;
            table.run(who, "review.newComment", json!({ "text": text }))?;
        }
        for editor in &mut heard(&mut table, order)? {
            assert_eq!(comments(editor)?, ["Zu hoch", "Zu niedrig"], "{order:?}");
        }
    }
    Ok(())
}

#[test]
fn both_replies_to_one_comment_stay_also_when_they_say_the_same() -> Done {
    for order in [[0, 1], [1, 0]] {
        for second in ["Nein", "Ja"] {
            let mut table = begun()?;
            table.find(0, "Miete")?;
            let id = table.run(0, "review.newComment", json!({ "text": "Zu hoch" }))?["id"].take();
            table.agree()?;
            for (who, text) in [(0, "Ja"), (1, second)] {
                table.run(who, "review.reply", json!({ "id": id, "text": text }))?;
            }
            let mut all = vec![
                "Ja on Zu hoch".to_owned(),
                format!("{second} on Zu hoch"),
                "Zu hoch".to_owned(),
            ];
            all.sort();
            for editor in &mut heard(&mut table, order)? {
                assert_eq!(comments(editor)?, all, "{order:?}");
            }
        }
    }
    Ok(())
}

fn count(editor: &mut Editor, id: &str) -> Result<usize, String> {
    let bytes = editor.save("shared.docx")?;
    let mut parts = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| e.to_string())?;
    let mut text = String::new();
    let mut part = parts
        .by_name("word/document.xml")
        .map_err(|error| error.to_string())?;
    std::io::Read::read_to_string(&mut part, &mut text).map_err(|error| error.to_string())?;
    Ok(text.matches(id).count())
}

#[test]
fn what_both_put_in_at_the_same_place_stays() -> Done {
    let table_of = |rows: usize| ("insert.table", json!({ "rows": rows, "cols": 2 }));
    let picture = |width: usize| {
        (
            "insert.picture",
            json!({ "data": STANDARD.encode(FOUR), "width": width }),
        )
    };
    let note = |_| ("references.footnote", json!({}));
    for order in [[0, 1], [1, 0]] {
        for (both, mark) in [
            ([table_of(2), table_of(3)], "<w:tbl>"),
            ([picture(40), picture(90)], "<w:drawing>"),
            ([note(0), note(1)], "<w:footnoteReference "),
        ] {
            let mut table = begun()?;
            for (who, (id, params)) in both.into_iter().enumerate() {
                table.run(who, "caret.docEnd", json!({}))?;
                table.run(who, id, params)?;
                if id == "references.footnote" {
                    table.write(who, ["Vertrag", "Rechnung"][who])?;
                }
            }
            for editor in &mut heard(&mut table, order)? {
                assert_eq!(count(editor, mark)?, 2, "{mark} {order:?}");
            }
        }
    }
    Ok(())
}

#[test]
fn a_reply_stays_when_the_comment_is_resolved_or_deleted_meanwhile() -> Done {
    for order in [[0, 1], [1, 0]] {
        for end in ["review.resolveComment", "review.deleteComment"] {
            let mut table = begun()?;
            table.find(0, "Miete")?;
            let id = table.run(0, "review.newComment", json!({ "text": "Zu hoch" }))?["id"].take();
            table.agree()?;
            table.run(0, end, json!({ "id": id, "resolved": true }))?;
            table.run(1, "review.reply", json!({ "id": id, "text": "Nein" }))?;
            for editor in &mut heard(&mut table, order)? {
                let all = comments(editor)?;
                assert_eq!(all, ["Nein on Zu hoch", "Zu hoch"], "{end} {order:?}");
            }
        }
    }
    Ok(())
}
