use office_grid::Editor;
use serde_json::{Value, json};

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");

type Done = Result<(), String>;

struct Pair([Editor; 2]);

impl Pair {
    fn new() -> Result<Self, String> {
        let one = || -> Result<Editor, String> {
            let mut editor = Editor::open("shared.xlsx", BLANK, None)?;
            editor.run("room.start", &json!({}))?;
            Ok(editor)
        };
        let mut pair = Self([one()?, one()?]);
        for (cell, input) in [("A1", "Miete"), ("A2", "Strom"), ("A3", "Wasser")] {
            pair.run(0, "cell.set", json!({ "cell": cell, "input": input }))?;
        }
        pair.settle()?;
        Ok(pair)
    }

    fn run(&mut self, who: usize, id: &str, params: Value) -> Result<Value, String> {
        Ok(self.0[who].run(id, &params)?["value"].take())
    }

    fn settle(&mut self) -> Done {
        for who in [0, 1, 0, 1] {
            let mut change = self.run(who, "room.mine", json!({}))?;
            if change.is_null() {
                continue;
            }
            for other in [0, 1] {
                change["own"] = json!(other == who);
                self.run(other, "room.take", change.clone())?;
            }
        }
        Ok(())
    }

    fn begin(&mut self, who: usize, cell: &str, note: bool) -> Result<Value, String> {
        self.run(who, "selection.set", json!({ "range": cell }))?;
        self.run(who, "surface.hold", json!({ "note": note }))
    }

    fn send(&mut self, who: usize, text: &str) -> Result<Value, String> {
        let author = ["Ada", "Ben"][who];
        self.run(
            who,
            "surface.remark",
            json!({ "text": text, "author": author }),
        )
    }

    fn told(&self, who: usize) -> Vec<String> {
        let list = self.0[who].remarks();
        list.as_array()
            .into_iter()
            .flatten()
            .map(|one| {
                format!(
                    "{} {} {} {}",
                    one["cell"], one["author"], one["text"], one["replies"]
                )
                .replace('"', "")
            })
            .collect()
    }
}

#[test]
fn a_comment_goes_to_the_cell_where_it_was_begun() -> Done {
    let mut pair = Pair::new()?;
    let begun = pair.begin(0, "A2", false)?;
    assert_eq!(
        (&begun["kind"], &begun["cell"]),
        (&json!("comment"), &json!("A2"))
    );
    pair.run(1, "home.insertRows", json!({ "rows": "1:2" }))?;
    pair.settle()?;
    pair.run(0, "selection.set", json!({ "range": "C9" }))?;
    let held = pair.run(0, "surface.held", json!({}))?;
    assert_eq!(
        (&held["gone"], &held["cell"]),
        (&json!(false), &json!("A4"))
    );
    pair.send(0, "Stimmt das?")?;
    pair.settle()?;
    assert_eq!(pair.told(1), ["A4 Ada Stimmt das? []"]);
    assert_eq!(pair.run(0, "surface.held", json!({}))?, Value::Null);
    Ok(())
}

#[test]
fn rows_put_in_by_the_one_who_writes_carry_the_place_too() -> Done {
    let mut pair = Pair::new()?;
    pair.begin(0, "A2", true)?;
    pair.run(0, "home.insertRows", json!({ "rows": "1:1" }))?;
    pair.send(0, "Vertrag prüfen")?;
    assert_eq!(pair.told(0), ["A3 Ada Vertrag prüfen []"]);
    Ok(())
}

#[test]
fn a_deleted_cell_or_sheet_is_told_as_gone_and_takes_nothing() -> Done {
    let mut pair = Pair::new()?;
    pair.begin(0, "A2", false)?;
    pair.run(1, "home.deleteRows", json!({ "rows": "2:2" }))?;
    pair.settle()?;
    assert_eq!(pair.run(0, "surface.held", json!({}))?["gone"], true);
    assert!(pair.send(0, "Stimmt das?").is_err());
    assert!(pair.told(0).is_empty());
    pair.begin(0, "A1", false)?;
    pair.run(1, "home.insertSheet", json!({}))?;
    pair.settle()?;
    pair.run(1, "home.deleteSheet", json!({ "sheet": "Tabelle1" }))?;
    pair.settle()?;
    assert_eq!(pair.run(0, "surface.held", json!({}))?["gone"], true);
    Ok(())
}

#[test]
fn a_comment_beside_one_that_came_first_answers_it() -> Done {
    let mut pair = Pair::new()?;
    pair.begin(0, "A2", false)?;
    pair.begin(1, "A2", false)?;
    pair.send(1, "Zu hoch")?;
    pair.settle()?;
    assert_eq!(pair.run(0, "surface.held", json!({}))?["kind"], "reply");
    pair.send(0, "Finde ich auch")?;
    pair.settle()?;
    assert_eq!(pair.told(1), ["A2 Ben Zu hoch [[Ada,Finde ich auch]]"]);
    Ok(())
}

#[test]
fn a_note_changed_by_another_is_not_written_over_unseen() -> Done {
    let mut pair = Pair::new()?;
    pair.begin(0, "A2", true)?;
    pair.send(0, "Vertrag prüfen")?;
    pair.settle()?;
    let begun = pair.begin(0, "A2", false)?;
    assert_eq!(
        (&begun["kind"], &begun["text"]),
        (&json!("note"), &json!("Vertrag prüfen"))
    );
    pair.begin(1, "A2", true)?;
    pair.send(1, "Vertrag ist gekündigt")?;
    pair.settle()?;
    assert_eq!(pair.run(0, "surface.held", json!({}))?["changed"], true);
    assert!(pair.send(0, "Vertrag prüfen bis Mai").is_err());
    assert_eq!(pair.told(0), ["A2 Ada Vertrag ist gekündigt []"]);
    let seen = pair.run(0, "surface.hold", json!({ "again": true }))?;
    assert_eq!(
        (&seen["text"], &seen["changed"]),
        (&json!("Vertrag ist gekündigt"), &json!(false))
    );
    pair.run(
        0,
        "surface.hold",
        json!({ "again": true, "shown": "noch älter" }),
    )?;
    assert!(pair.send(0, "blind").is_err());
    pair.run(0, "surface.hold", json!({ "again": true }))?;
    pair.send(0, "Vertrag ist gekündigt, Ende Mai")?;
    assert_eq!(pair.told(0), ["A2 Ada Vertrag ist gekündigt, Ende Mai []"]);
    Ok(())
}

#[test]
fn an_emptied_note_goes_away_and_an_empty_one_never_comes() -> Done {
    let mut pair = Pair::new()?;
    pair.begin(0, "A2", true)?;
    pair.send(0, " ")?;
    assert!(pair.told(0).is_empty());
    pair.begin(0, "A2", true)?;
    pair.send(0, "Vertrag prüfen")?;
    pair.begin(0, "A2", true)?;
    pair.send(0, "")?;
    assert!(pair.told(0).is_empty());
    pair.run(0, "edit.undo", json!({}))?;
    assert_eq!(pair.told(0), ["A2 Ada Vertrag prüfen []"]);
    Ok(())
}

#[test]
fn a_protected_sheet_refuses_before_anything_is_written() -> Done {
    let mut pair = Pair::new()?;
    pair.run(0, "review.protectSheet", json!({}))?;
    let refused = pair.begin(0, "A2", false);
    assert!(refused.is_err_and(|reason| reason.contains("protected")));
    Ok(())
}

#[test]
fn two_comments_sent_to_one_cell_at_once_are_both_kept() -> Done {
    let mut pair = Pair::new()?;
    for (who, text) in [(0, "Zu hoch"), (1, "Zu niedrig")] {
        pair.begin(who, "A2", false)?;
        pair.send(who, text)?;
    }
    pair.settle()?;
    let all = ["A2 Ada Zu hoch [[Ben,Zu niedrig]]"];
    assert_eq!(
        (pair.told(0), pair.told(1)),
        (
            all.map(String::from).to_vec(),
            all.map(String::from).to_vec()
        )
    );
    for (who, text) in [(0, "Eher ja"), (1, "Eher nein")] {
        pair.begin(who, "A2", false)?;
        pair.send(who, text)?;
    }
    pair.settle()?;
    assert_eq!(pair.told(0), pair.told(1));
    assert!(
        pair.told(0)[0].contains("Eher ja") && pair.told(0)[0].contains("Eher nein"),
        "{:?}",
        pair.told(0)
    );
    Ok(())
}

#[test]
fn a_note_and_a_comment_or_two_notes_at_once_keep_all_words() -> Done {
    for (notes, all) in [
        ([true, true], "A2 Ada Zu hoch\nZu niedrig []"),
        ([true, false], "A2 Ben Zu niedrig [[Ada,Zu hoch]]"),
        ([false, true], "A2 Ada Zu hoch [[Ben,Zu niedrig]]"),
    ] {
        let mut pair = Pair::new()?;
        for (who, text) in [(0, "Zu hoch"), (1, "Zu niedrig")] {
            pair.begin(who, "A2", notes[who])?;
            pair.send(who, text)?;
        }
        pair.settle()?;
        let all = all.replace('\n', "\\n");
        assert_eq!((pair.told(0), pair.told(1)), (vec![all.clone()], vec![all]));
    }
    Ok(())
}

#[test]
fn an_answer_outlives_the_thread_deleted_at_the_same_time() -> Done {
    let mut pair = Pair::new()?;
    pair.begin(0, "A2", false)?;
    pair.send(0, "Zu hoch")?;
    pair.settle()?;
    pair.run(
        0,
        "review.deleteComment",
        json!({ "cell": "A2", "primaryOnly": true }),
    )?;
    pair.begin(1, "A2", false)?;
    pair.send(1, "Finde ich nicht")?;
    pair.settle()?;
    assert_eq!(pair.told(0), pair.told(1));
    assert_eq!(pair.told(0), ["A2 Ada Zu hoch [[Ben,Finde ich nicht]]"]);
    Ok(())
}
