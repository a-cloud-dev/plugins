use office_word::Editor;
use serde_json::{Value, json};

const REPORT: &[u8] = include_bytes!("../../../../plugins/office/templates/report-en.docx");
const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.docx");

type Done = Result<(), String>;

struct Table {
    people: Vec<Editor>,
}

impl Table {
    fn with(bytes: &[u8], people: usize) -> Result<Self, String> {
        let people = (0..people)
            .map(|_| {
                let mut editor = Editor::open("shared.docx", bytes, None)?;
                editor.run("room.start", &json!({}))?;
                Ok(editor)
            })
            .collect::<Result<_, String>>()?;
        Ok(Self { people })
    }

    fn run(&mut self, who: usize, id: &str, params: Value) -> Result<Value, String> {
        Ok(self.people[who].run(id, &params)?["value"].take())
    }

    fn write(&mut self, who: usize, text: &str) -> Done {
        self.run(who, "text.insert", json!({ "text": text }))
            .map(drop)
    }

    fn find(&mut self, who: usize, text: &str) -> Done {
        self.run(who, "select.text", json!({ "text": text }))
            .map(drop)
    }

    fn tell(&mut self, who: usize) -> Result<bool, String> {
        let mut change = self.run(who, "room.mine", json!({}))?;
        if change.is_null() {
            return Ok(false);
        }
        for other in 0..self.people.len() {
            change["own"] = json!(other == who);
            self.run(other, "room.take", change.clone())?;
        }
        Ok(true)
    }

    fn settle(&mut self) -> Done {
        for _ in 0..4 {
            for who in 0..self.people.len() {
                self.tell(who)?;
            }
        }
        for who in 0..self.people.len() {
            assert!(!self.tell(who)?, "{who} still has something to say");
        }
        Ok(())
    }

    fn text(&mut self, who: usize) -> Result<String, String> {
        let value = self.run(who, "document.text", json!({}))?;
        Ok(value["text"]
            .as_str()
            .or(value.as_str())
            .unwrap_or_default()
            .to_owned())
    }

    fn agree(&mut self) -> Result<String, String> {
        self.settle()?;
        let first = self.text(0)?;
        for who in 1..self.people.len() {
            assert_eq!(self.text(who)?, first);
        }
        Ok(first)
    }
}

#[test]
fn two_people_write_in_one_paragraph() -> Done {
    let mut table = Table::with(BLANK, 2)?;
    table.write(0, "The harbour is quiet.")?;
    table.agree()?;
    table.run(0, "caret.docStart", json!({}))?;
    table.write(0, "Today: ")?;
    table.run(1, "caret.docEnd", json!({}))?;
    table.write(1, " Boats sleep.")?;
    table.find(0, "quiet")?;
    table.run(0, "format.bold", json!({}))?;
    let text = table.agree()?;
    assert_eq!(text.trim_end(), "Today: The harbour is quiet. Boats sleep.");
    table.find(1, "quiet")?;
    assert_eq!(table.run(1, "format.state", json!({}))?["bold"], true);
    Ok(())
}

#[test]
fn what_is_written_while_a_step_is_under_way_can_follow_it() -> Done {
    let mut table = Table::with(BLANK, 2)?;
    table.write(0, "one")?;
    let mut sent = table.run(0, "room.mine", json!({}))?;
    assert_eq!(table.run(0, "room.ahead", json!({}))?, Value::Null);
    table.write(0, " two")?;
    let ahead = table.run(0, "room.ahead", json!({}))?;
    assert_eq!(table.run(0, "room.ahead", json!({}))?, ahead);

    table.run(1, "room.take", sent.clone())?;
    table.run(1, "room.take", ahead)?;
    assert_eq!(table.text(1)?.trim_end(), "one two");

    sent["own"] = json!(true);
    table.run(0, "room.take", sent)?;
    let left = table.run(0, "room.ahead", json!({}))?;
    assert_eq!(table.run(0, "room.mine", json!({}))?, left);
    Ok(())
}

#[test]
fn undo_takes_back_only_what_i_did() -> Done {
    let mut table = Table::with(BLANK, 2)?;
    table.write(0, "one")?;
    table.agree()?;
    table.run(1, "caret.docEnd", json!({}))?;
    table.write(1, " two")?;
    table.agree()?;
    table.run(0, "caret.docEnd", json!({}))?;
    table.write(0, " three")?;
    table.agree()?;
    table.run(1, "edit.undo", json!({}))?;
    assert_eq!(table.agree()?.trim_end(), "one three");
    table.run(0, "edit.undo", json!({}))?;
    assert_eq!(table.agree()?.trim_end(), "one");
    table.run(1, "edit.redo", json!({}))?;
    assert_eq!(table.agree()?.trim_end(), "one two");
    table.run(0, "edit.undo", json!({}))?;
    assert_eq!(table.agree()?.trim_end(), " two");
    table.run(0, "edit.redo", json!({}))?;
    table.run(0, "edit.redo", json!({}))?;
    let text = table.agree()?;
    assert!(
        text.contains("one") && text.contains("two") && text.contains("three"),
        "{text}"
    );
    Ok(())
}

#[test]
fn enter_and_typing_in_the_same_paragraph_go_together() -> Done {
    let mut table = Table::with(BLANK, 2)?;
    table.write(0, "Left right")?;
    table.agree()?;
    table.find(0, " ")?;
    table.run(0, "text.newParagraph", json!({}))?;
    table.run(1, "caret.docEnd", json!({}))?;
    table.write(1, " and more")?;
    assert_eq!(table.agree()?.trim_end(), "Left\nright and more");
    Ok(())
}

#[test]
fn tables_pictures_comments_lists_and_tracked_changes_reach_everyone() -> Done {
    let mut table = Table::with(REPORT, 3)?;
    table.run(0, "caret.docEnd", json!({}))?;
    table.run(0, "insert.table", json!({ "rows": 2, "cols": 2 }))?;
    table.write(0, "cell")?;
    table.settle()?;
    table.find(1, "Results")?;
    table.run(1, "review.newComment", json!({ "text": "Which month?" }))?;
    table.settle()?;
    for who in [1, 2] {
        table.run(who, "review.trackChanges", json!({ "on": true }))?;
    }
    table.find(1, "pilot")?;
    table.write(1, "trial")?;
    table.find(2, "Next review")?;
    table.write(2, "Later")?;
    table.agree()?;
    let saved: Vec<Vec<u8>> = table
        .people
        .iter()
        .map(|editor| editor.save("a.docx"))
        .collect::<Result<_, _>>()?;
    let mut read = saved
        .iter()
        .map(|bytes| Editor::open("a.docx", bytes, None));
    let mut first = read.next().ok_or("nobody")??;
    let list = first.run("review.list", &json!({}));
    for other in read {
        assert_eq!(other?.run("review.list", &json!({})), list);
    }
    Ok(())
}

#[test]
fn comments_notes_and_lists_made_at_once_stay_two() -> Done {
    let mut table = Table::with(REPORT, 2)?;
    for (who, place) in [(0, "Results"), (1, "Next review")] {
        table.find(who, place)?;
        table.run(
            who,
            "review.newComment",
            json!({ "text": format!("From {who}") }),
        )?;
        table.find(who, place)?;
        table.run(who, "para.numbering", json!({}))?;
        table.run(who, "references.footnote", json!({}))?;
        table.write(who, &format!("Note {who}"))?;
        table.people[who].view();
        let page = json!({ "page": 0, "x": 200.0, "y": 200.0, "count": 1 });
        table.run(who, "surface.press", page)?;
    }
    table.agree()?;
    for (who, person) in table.people.iter().enumerate() {
        let bytes = person.save("a.docx")?;
        let mut read = Editor::open("a.docx", &bytes, None)?;
        let all = read
            .run("document.inspect", &json!({ "text": true }))?
            .to_string();
        let comments = read.run("review.comments", &json!({}))?.to_string();
        for part in ["Note 0", "Note 1"] {
            assert!(all.contains(part), "{part} is missing for {who}: {all}");
        }
        for part in ["From 0", "From 1"] {
            assert!(
                comments.contains(part),
                "{part} is missing for {who}: {comments}"
            );
        }
    }
    table.run(1, "edit.undo", json!({}))?;
    table.run(1, "edit.undo", json!({}))?;
    table.run(1, "edit.undo", json!({}))?;
    table.run(1, "edit.undo", json!({}))?;
    table.agree()?;
    let comments = table.run(1, "review.comments", json!({}))?.to_string();
    assert!(
        comments.contains("From 0") && !comments.contains("From 1"),
        "{comments}"
    );
    Ok(())
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % sides
    }
}

fn something(table: &mut Table, who: usize, dice: &mut Dice) -> Done {
    let words = [
        "pilot", "members", "November", "archive", "review", "Results",
    ];
    let word = words[usize::try_from(dice.roll(6)).unwrap_or(0)];
    let found = table.find(who, word).is_ok();
    let (id, params) = match dice.roll(10) {
        0 => ("format.bold", json!({})),
        1 => ("text.delete", json!({})),
        2 => ("text.newParagraph", json!({})),
        3 => ("edit.undo", json!({})),
        4 => ("edit.redo", json!({})),
        5 => ("para.align", json!({ "align": "center" })),
        6 if found => ("edit.cut", json!({})),
        _ => (
            "text.insert",
            json!({ "text": format!("{who}{} ", dice.roll(100)) }),
        ),
    };
    table.run(who, id, params).map(drop).or(Ok(()))
}

#[test]
fn whatever_three_people_do_at_once_ends_in_one_document() -> Done {
    for seed in 1..=12 {
        let mut dice = Dice(seed * 7919);
        let mut table = Table::with(REPORT, 3)?;
        for _ in 0..40 {
            for who in 0..3 {
                for _ in 0..dice.roll(3) {
                    something(&mut table, who, &mut dice)?;
                }
            }
            let who = usize::try_from(dice.roll(3)).unwrap_or(0);
            table
                .tell(who)
                .map_err(|error| format!("seed {seed}: {error}"))?;
        }
        table
            .agree()
            .map_err(|error| format!("seed {seed}: {error}"))?;
    }
    Ok(())
}

#[test]
fn who_comes_later_starts_from_the_agreed_file() -> Done {
    let mut table = Table::with(REPORT, 2)?;
    table.find(0, "Results")?;
    table.write(0, "Outcome")?;
    table.settle()?;
    table.find(1, "pilot")?;
    table.write(1, "not yet told")?;
    let bytes = table.people[1].agreed("shared.docx", false)?;
    let mut late = Editor::open("shared.docx", &bytes, None)?;
    late.run("room.start", &json!({}))?;
    table.people.push(late);
    let text = table.agree()?;
    assert!(text.contains("Outcome") && text.contains("not yet told"));
    Ok(())
}

#[test]
fn a_new_file_under_my_hands_keeps_what_i_have_not_told() -> Done {
    let mut table = Table::with(REPORT, 2)?;
    table.find(0, "Results")?;
    table.write(0, "Outcome")?;
    table.find(1, "Next review")?;
    table.write(1, "Later")?;
    let bytes = table.people[0].save("shared.docx")?;
    table.people[1].renew("shared.docx", &bytes, false)?;
    let text = table.text(1)?;
    assert!(text.contains("Outcome") && text.contains("Later"), "{text}");
    Ok(())
}

#[test]
fn a_file_saved_elsewhere_keeps_what_was_agreed_since() -> Done {
    let mut table = Table::with(REPORT, 2)?;
    let mut elsewhere = Editor::open("shared.docx", REPORT, None)?;
    elsewhere.run("select.text", &json!({ "text": "Results" }))?;
    elsewhere.run("text.insert", &json!({ "text": "Elsewhere" }))?;
    let bytes = elsewhere.save("shared.docx")?;
    table.find(1, "Next review")?;
    table.write(1, "Agreed")?;
    table.settle()?;
    table.find(0, "pilot")?;
    table.write(0, "Mine")?;
    table.people[0].renew("shared.docx", &bytes, true)?;
    table.people[1].renew("shared.docx", &bytes, false)?;
    let text = table.agree()?;
    for part in ["Elsewhere", "Agreed", "Mine"] {
        assert_eq!(text.matches(part).count(), 1, "{part}: {text}");
    }
    Ok(())
}
