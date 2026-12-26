use office_word::Editor;
use serde_json::{Value, json};

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.docx");

type Done = Result<(), String>;

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % sides as u64).unwrap_or(0)
    }
}

fn run(editor: &mut Editor, id: &str, params: &Value) -> Result<Value, String> {
    Ok(editor.run(id, params)?["value"].take())
}

fn joined() -> Result<Editor, String> {
    let mut editor = Editor::open("shared.docx", BLANK, None)?;
    editor.run("room.start", &json!({}))?;
    Ok(editor)
}

fn tell(from: &mut Editor, to: &mut Editor) -> Done {
    let mut change = run(from, "room.mine", &json!({}))?;
    if change.is_null() {
        return Ok(());
    }
    change["own"] = json!(true);
    run(from, "room.take", &change)?;
    change["own"] = json!(false);
    run(to, "room.take", &change).map(drop)
}

fn press(editor: &mut Editor, letter: char) -> Done {
    match letter {
        '\n' => run(editor, "text.newParagraph", &json!({})),
        _ => run(editor, "text.insert", &json!({ "text": letter })),
    }
    .map(drop)
}

fn text(editor: &mut Editor) -> Result<String, String> {
    let value = run(editor, "document.text", &json!({}))?;
    let text = value["text"].as_str().or(value.as_str());
    Ok(text.unwrap_or_default().to_owned())
}

#[test]
fn who_writes_beside_lines_that_are_alike_stays_in_their_own() -> Done {
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
    for round in 0..300 {
        let (mut ada, mut ben) = (joined()?, joined()?);
        for letter in "\n7\n".chars() {
            press(&mut ada, letter)?;
        }
        tell(&mut ada, &mut ben)?;
        run(&mut ada, "caret.docStart", &json!({}))?;
        run(&mut ben, "caret.docEnd", &json!({}))?;
        let mut written = || -> Vec<char> {
            (0..14)
                .map(|_| ['1', '1', '2', '\n', ';'][dice.roll(5)])
                .collect()
        };
        let (one, other) = (written(), written());
        let (mut mine, mut yours) = (one.iter(), other.iter());
        while mine.len() + yours.len() > 0 {
            match dice.roll(5) {
                0 => tell(&mut ada, &mut ben)?,
                1 => tell(&mut ben, &mut ada)?,
                2 | 3 => mine
                    .next()
                    .map_or(Ok(()), |letter| press(&mut ada, *letter))?,
                _ => yours
                    .next()
                    .map_or(Ok(()), |letter| press(&mut ben, *letter))?,
            }
        }
        tell(&mut ada, &mut ben)?;
        tell(&mut ben, &mut ada)?;
        let whole = format!(
            "{}\n7\n{}",
            String::from_iter(&one),
            String::from_iter(&other)
        );
        assert_eq!(text(&mut ada)?, whole, "{round}");
        assert_eq!(text(&mut ben)?, whole, "{round}");
    }
    Ok(())
}

#[test]
fn who_stands_at_the_end_of_a_line_stays_there_when_a_line_comes_below() -> Done {
    let (mut ada, mut ben) = (joined()?, joined()?);
    for letter in "12\n34".chars() {
        press(&mut ada, letter)?;
    }
    tell(&mut ada, &mut ben)?;
    run(&mut ben, "caret.docStart", &json!({}))?;
    run(&mut ben, "caret.end", &json!({}))?;
    run(&mut ada, "caret.home", &json!({}))?;
    for letter in "56\n".chars() {
        press(&mut ada, letter)?;
    }
    tell(&mut ada, &mut ben)?;
    press(&mut ben, '9')?;
    tell(&mut ben, &mut ada)?;
    press(&mut ada, '8')?;
    tell(&mut ada, &mut ben)?;
    assert_eq!(text(&mut ben)?, "129\n56\n834");
    assert_eq!(text(&mut ada)?, "129\n56\n834");
    Ok(())
}

#[test]
fn who_writes_in_a_table_stays_in_their_cell_when_a_row_and_a_column_come_before() -> Done {
    let (mut ada, mut ben) = (joined()?, joined()?);
    run(&mut ada, "insert.table", &json!({ "rows": 2, "cols": 2 }))?;
    press(&mut ada, '1')?;
    tell(&mut ada, &mut ben)?;
    run(&mut ben, "select.text", &json!({ "text": "1" }))?;
    run(&mut ben, "caret.end", &json!({}))?;
    press(&mut ben, '2')?;
    run(&mut ada, "table.insertRowAbove", &json!({}))?;
    tell(&mut ada, &mut ben)?;
    press(&mut ben, '3')?;
    run(&mut ada, "table.insertColumnLeft", &json!({}))?;
    tell(&mut ada, &mut ben)?;
    press(&mut ben, '4')?;
    tell(&mut ben, &mut ada)?;
    for editor in [&mut ada, &mut ben] {
        let found = text(editor)?;
        assert!(found.contains("1234"), "{found:?}");
    }
    Ok(())
}
