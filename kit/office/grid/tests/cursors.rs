use office_grid::Editor;
use serde_json::{Value, json};

const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");
const NAME: &str = "shared.xlsx";
const ROWS: usize = 12;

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
    let done = editor.run(id, params);
    Ok(done.map_err(|error| format!("{id} {params}: {error}"))?["value"].take())
}

fn joined() -> Result<Editor, String> {
    let mut editor = Editor::open(NAME, BLANK, None)?;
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
    run(to, "room.take", &change)?;
    Ok(())
}

fn go(editor: &mut Editor, cell: &str) -> Done {
    run(editor, "edit.goTo", &json!({ "reference": cell })).map(drop)
}

fn enter(editor: &mut Editor, text: &str) -> Done {
    run(
        editor,
        "surface.enter",
        &json!({ "text": text, "then": "down" }),
    )
    .map(drop)
}

fn column(editor: &mut Editor, name: char, rows: usize) -> Result<Vec<String>, String> {
    let read = |row: usize| {
        let cell = json!({ "cell": format!("{name}{}", row + 1) });
        let found = run(editor, "cell.get", &cell)?;
        Ok(found["value"].to_string().replace(".0", ""))
    };
    (0..rows).map(read).collect()
}

#[test]
fn who_types_beside_columns_that_are_alike_stays_in_their_own() -> Done {
    let mut dice = Dice(0x51ed_270b_a1c3_9d47);
    for round in 0..300 {
        let (mut ada, mut ben) = (joined()?, joined()?);
        let lists: Vec<Vec<String>> = (0..4)
            .map(|column| {
                let one = |row: usize| match column {
                    3 => (row + 1101).to_string(),
                    _ => (row % (1 + round % 12) + 101).to_string(),
                };
                (0..ROWS).map(one).collect()
            })
            .collect();
        for (first, second) in [(('H', 0), ('I', 1)), (('K', 2), ('J', 3))] {
            go(&mut ada, &format!("{}1", first.0))?;
            go(&mut ben, &format!("{}1", second.0))?;
            let (mut one, mut other) = (lists[first.1].iter(), lists[second.1].iter());
            let mut left = 2 * ROWS;
            while left > 0 {
                match dice.roll(5) {
                    0 => tell(&mut ada, &mut ben)?,
                    1 => tell(&mut ben, &mut ada)?,
                    2 | 3 => {
                        if let Some(text) = one.next() {
                            enter(&mut ada, text)?;
                            left -= 1;
                        }
                    }
                    _ => {
                        if let Some(text) = other.next() {
                            enter(&mut ben, text)?;
                            left -= 1;
                        }
                    }
                }
            }
        }
        tell(&mut ada, &mut ben)?;
        tell(&mut ben, &mut ada)?;
        for (name, list) in ['H', 'I', 'K', 'J'].into_iter().zip(&lists) {
            for editor in [&mut ada, &mut ben] {
                assert_eq!(&column(editor, name, ROWS)?, list, "{round} {name}");
            }
        }
    }
    Ok(())
}
