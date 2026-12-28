use office_grid::Editor;
use serde_json::{Value, json};

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");
const NAME: &str = "shared.xlsx";

type Done = Result<(), String>;

fn opened(bytes: &[u8]) -> Result<Editor, String> {
    let mut editor = Editor::open(NAME, bytes, None)?;
    editor.run("room.start", &json!({}))?;
    Ok(editor)
}

fn run(editor: &mut Editor, id: &str, params: Value) -> Result<Value, String> {
    Ok(editor.run(id, &params)?["value"].take())
}

fn settle(people: &mut [Editor; 2], order: [usize; 2]) -> Done {
    for who in order.repeat(3) {
        let mut change = run(&mut people[who], "room.mine", json!({}))?;
        if change.is_null() {
            continue;
        }
        for (other, editor) in people.iter_mut().enumerate() {
            change["own"] = json!(other == who);
            run(editor, "room.take", change.clone())?;
        }
    }
    Ok(())
}

fn told(editor: &Editor) -> Vec<String> {
    let said = |one: &Value| {
        let replies = one["replies"].as_array().into_iter().flatten();
        let replies = replies.map(|reply| format!("{}: {}", reply[0], reply[1]));
        let first = format!("{} {}: {}", one["cell"], one["author"], one["text"]);
        let all: Vec<_> = std::iter::once(first).chain(replies).collect();
        all.join(" / ").replace('"', "")
    };
    let list = editor.remarks();
    list.as_array().into_iter().flatten().map(said).collect()
}

fn at_once(
    before: &[(&str, Value)],
    order: [usize; 2],
    [first, second]: [(&str, Value); 2],
) -> Result<Vec<String>, String> {
    let mut people = [opened(BLANK)?, opened(BLANK)?];
    for (id, params) in before {
        run(&mut people[0], id, params.clone())?;
    }
    settle(&mut people, [0, 1])?;
    run(&mut people[0], first.0, first.1)?;
    run(&mut people[1], second.0, second.1)?;
    settle(&mut people, order)?;
    let all = told(&people[0]);
    assert_eq!(told(&people[1]), all);
    for person in &mut people {
        let again = opened(&person.save(NAME)?)?;
        assert_eq!(told(&again), all, "read again");
    }
    Ok(all)
}

fn said(id: &'static str, author: &str, text: &str) -> (&'static str, Value) {
    (id, json!({ "cell": "A2", "author": author, "text": text }))
}

const COMMENT: &str = "review.newComment";
const NOTE: &str = "review.newNote";
const REPLY: &str = "review.replyComment";

#[test]
fn both_comments_stay_whoever_is_heard_first() -> Done {
    let both = || {
        [
            said(COMMENT, "Ada", "Zu hoch"),
            said(COMMENT, "Ben", "Zu niedrig"),
        ]
    };
    assert_eq!(
        at_once(&[], [0, 1], both())?,
        ["A2 Ada: Zu hoch / Ben: Zu niedrig"]
    );
    assert_eq!(
        at_once(&[], [1, 0], both())?,
        ["A2 Ben: Zu niedrig / Ada: Zu hoch"]
    );
    Ok(())
}

#[test]
fn notes_and_a_comment_beside_a_note_keep_all_words() -> Done {
    for (kinds, all) in [
        ([NOTE, NOTE], "A2 Ada: Zu hoch\\nZu niedrig"),
        ([NOTE, COMMENT], "A2 Ben: Zu niedrig / Ada: Zu hoch"),
        ([COMMENT, NOTE], "A2 Ada: Zu hoch / Ben: Zu niedrig"),
    ] {
        let both = [
            said(kinds[0], "Ada", "Zu hoch"),
            said(kinds[1], "Ben", "Zu niedrig"),
        ];
        assert_eq!(at_once(&[], [0, 1], both)?, [all]);
    }
    Ok(())
}

#[test]
fn both_replies_to_one_comment_stay_also_when_they_say_the_same() -> Done {
    let before = [said(COMMENT, "Ada", "Zu hoch")];
    for order in [[0, 1], [1, 0]] {
        for texts in [["Ja", "Nein"], ["Ja", "Ja"]] {
            let both = [said(REPLY, "Ada", texts[0]), said(REPLY, "Ben", texts[1])];
            let all = at_once(&before, order, both)?;
            let [one] = all.as_slice() else {
                return Err(format!("{all:?}"));
            };
            assert!(one.starts_with("A2 Ada: Zu hoch / "), "{all:?}");
            for reply in [format!("Ada: {}", texts[0]), format!("Ben: {}", texts[1])] {
                assert!(one.contains(&format!(" / {reply}")), "{order:?} {all:?}");
            }
        }
    }
    Ok(())
}

#[test]
fn a_reply_stays_when_the_comment_is_resolved_or_deleted_meanwhile() -> Done {
    let before = [said(COMMENT, "Ada", "Zu hoch")];
    for order in [[0, 1], [1, 0]] {
        for end in [
            ("review.resolveComment", json!({ "cell": "A2" })),
            (
                "review.deleteComment",
                json!({ "cell": "A2", "primaryOnly": true }),
            ),
        ] {
            let both = [end, said(REPLY, "Ben", "Nein")];
            assert_eq!(
                at_once(&before, order, both)?,
                ["A2 Ada: Zu hoch / Ben: Nein"]
            );
        }
    }
    Ok(())
}

#[test]
fn both_changes_of_one_note_stay() -> Done {
    let before = [said(NOTE, "Ada", "Miete prüfen")];
    for (order, texts, all) in [
        (
            [0, 1],
            ["Miete im Mai prüfen", "Miete prüfen, eilig"],
            "Miete im Mai prüfen, eilig",
        ),
        (
            [1, 0],
            ["Miete bitte prüfen", "Kosten prüfen"],
            "Kosten bitte prüfen",
        ),
        (
            [0, 1],
            ["Miete am Montag prüfen", "Miete am Freitag prüfen"],
            "Miete am Montag prüfen\\nMiete am Freitag prüfen",
        ),
    ] {
        let both = texts.map(|text| said(NOTE, "Ada", text));
        let all = format!("A2 Ada: {all}");
        assert_eq!(at_once(&before, order, both)?, [all], "{order:?}");
    }
    Ok(())
}

#[test]
fn a_note_changed_while_it_becomes_a_comment_keeps_both() -> Done {
    let before = [said(NOTE, "Ada", "Miete prüfen")];
    for order in [[0, 1], [1, 0]] {
        let both = [
            said(NOTE, "Ada", "Miete im Mai prüfen"),
            said(COMMENT, "Ben", "Zu hoch"),
        ];
        let all = at_once(&before, order, both)?;
        assert_eq!(
            all,
            ["A2 Ben: Zu hoch / Ada: Miete im Mai prüfen"],
            "{order:?}"
        );
    }
    Ok(())
}
