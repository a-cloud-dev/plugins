use office_deck::Editor;
use serde_json::{Value, json};

use super::{Done, NAME, PITCH, Table};

fn comments(editor: &mut Editor) -> Result<Vec<String>, String> {
    let list = editor.run("comment.list", &json!({ "slide": 0 }))?["value"].take();
    let text = |one: &Value| one["text"].as_str().unwrap_or_default().to_owned();
    let mut all = Vec::new();
    for one in list.as_array().into_iter().flatten() {
        all.push(text(one));
        let replies = one["replies"].as_array().into_iter().flatten();
        all.extend(replies.map(|reply| format!("{} on {}", text(reply), text(one))));
    }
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
        all.push(Editor::open(NAME, &person.save(NAME)?, None)?);
    }
    all.append(&mut table.people);
    Ok(all)
}

fn signed() -> Result<Table, String> {
    let mut table = Table::with(PITCH, 2)?;
    for (who, name) in [(0, "Ada"), (1, "Ben")] {
        table.run(who, "office.sign", json!({ "name": name }))?;
    }
    Ok(table)
}

#[test]
fn both_comments_on_one_slide_and_one_shape_stay() -> Done {
    for order in [[0, 1], [1, 0]] {
        for on_shape in [false, true] {
            let mut table = signed()?;
            let shape = table.boxed(0, "Miete", 10)?;
            table.agree()?;
            for (who, text) in [(0, "Zu hoch"), (1, "Zu niedrig")] {
                let mut params = json!({ "text": text });
                if on_shape {
                    params["id"] = shape.clone();
                }
                table.run(who, "comment.add", params)?;
            }
            for editor in &mut heard(&mut table, order)? {
                assert_eq!(comments(editor)?, ["Zu hoch", "Zu niedrig"], "{order:?}");
            }
        }
    }
    Ok(())
}

#[test]
fn both_replies_to_one_comment_stay_also_when_they_say_the_same() -> Done {
    for order in [[0, 1], [1, 0]] {
        for second in ["Nein", "Ja"] {
            let mut table = signed()?;
            table.run(0, "comment.add", json!({ "text": "Zu hoch" }))?;
            table.agree()?;
            for (who, text) in [(0, "Ja"), (1, second)] {
                table.run(who, "comment.reply", json!({ "index": 0, "text": text }))?;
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

#[test]
fn replies_and_new_comments_of_both_all_stay() -> Done {
    for order in [[0, 1], [1, 0]] {
        for more in [[true, false], [false, true], [true, true]] {
            let mut table = signed()?;
            table.run(0, "comment.add", json!({ "text": "Zu hoch" }))?;
            table.agree()?;
            let mut all = vec!["Zu hoch".to_owned()];
            for (who, name) in [(0, "Ada"), (1, "Ben")] {
                table.run(who, "comment.reply", json!({ "index": 0, "text": name }))?;
                all.push(format!("{name} on Zu hoch"));
                if more[who] {
                    let text = format!("Neu von {name}");
                    table.run(who, "comment.add", json!({ "text": text }))?;
                    all.push(text);
                }
            }
            all.sort();
            for editor in &mut heard(&mut table, order)? {
                assert_eq!(comments(editor)?, all, "{order:?} {more:?}");
            }
        }
    }
    Ok(())
}

#[test]
fn a_reply_stays_when_the_comment_is_resolved_or_deleted_meanwhile() -> Done {
    for order in [[0, 1], [1, 0]] {
        for end in ["comment.resolve", "comment.delete"] {
            let mut table = signed()?;
            table.run(0, "comment.add", json!({ "text": "Zu hoch" }))?;
            table.agree()?;
            table.run(0, end, json!({ "index": 0, "resolved": true }))?;
            table.run(1, "comment.reply", json!({ "index": 0, "text": "Nein" }))?;
            for editor in &mut heard(&mut table, order)? {
                assert_eq!(
                    comments(editor)?,
                    ["Nein on Zu hoch", "Zu hoch"],
                    "{end} {order:?}"
                );
            }
        }
    }
    Ok(())
}
