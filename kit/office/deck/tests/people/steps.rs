use serde_json::json;

use super::{Done, PITCH, Table, has};

const WORDS: [&str; 3] = [
    "The lighthouse by the harbour ",
    "A sailing boat in the evening ",
    "Seven gulls over the old quay ",
];

fn three_in_one_box() -> Result<Table, String> {
    let mut table = Table::with(PITCH, 3)?;
    let shape = table.boxed(0, "1. 2. 3.", 10)?;
    table.agree()?;
    for (who, place) in [0, 3, 6].into_iter().enumerate() {
        table.run(who, "text.edit", json!({ "id": shape, "at": [0, place] }))?;
    }
    Ok(table)
}

fn typed(table: &mut Table, who: usize, text: &str) -> Done {
    table.run(who, "office.type", json!({ "text": text }))?;
    Ok(())
}

#[test]
fn a_typing_step_goes_on_while_two_others_write() -> Done {
    let mut table = three_in_one_box()?;
    for at in 0..WORDS[0].len() {
        for (who, words) in WORDS.iter().enumerate() {
            typed(&mut table, who, &words[at..=at])?;
            table.tell(who)?;
        }
    }
    let [first, second, third] = WORDS;
    let whole = format!(" {first}1. {second}2. {third}3.");
    let all = table.agree()?;
    assert!(has(&all, &whole), "{all:?}");

    table.run(1, "edit.undo", json!({}))?;
    let all = table.agree()?;
    assert!(has(&all, &format!(" {first}1. 2. {third}3.")), "{all:?}");
    table.run(0, "edit.undo", json!({}))?;
    let all = table.agree()?;
    assert!(has(&all, &format!(" 1. 2. {third}3.")), "{all:?}");
    table.run(1, "edit.redo", json!({}))?;
    table.run(0, "edit.redo", json!({}))?;
    let all = table.agree()?;
    assert!(has(&all, &whole), "{all:?}");
    Ok(())
}

#[test]
fn a_typing_step_ends_after_a_rest() -> Done {
    let mut table = three_in_one_box()?;
    for word in ["one", "two"] {
        for letter in word.split_inclusive(|_: char| true) {
            typed(&mut table, 1, letter)?;
            typed(&mut table, 0, "x")?;
            table.settle()?;
        }
        table.run(1, "office.rest", json!({}))?;
    }
    table.run(1, "edit.undo", json!({}))?;
    let all = table.agree()?;
    assert!(has(&all, " xxxxxx1. one2. 3."), "{all:?}");
    table.run(0, "edit.undo", json!({}))?;
    table.run(1, "edit.undo", json!({}))?;
    let all = table.agree()?;
    assert!(has(&all, " 1. 2. 3."), "{all:?}");
    Ok(())
}
