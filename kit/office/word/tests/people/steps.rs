use serde_json::json;

use super::{BLANK, Done, Table};

const WORDS: [&str; 3] = [
    "The lighthouse by the harbour ",
    "A sailing boat in the evening ",
    "Seven gulls over the old quay ",
];

fn all_at_once(table: &mut Table) -> Done {
    for at in 0..WORDS[0].len() {
        for (who, words) in WORDS.iter().enumerate() {
            table.write(who, &words[at..=at])?;
            table.tell(who)?;
        }
    }
    Ok(())
}

fn three_beside_each_other() -> Result<Table, String> {
    let mut table = Table::with(BLANK, 3)?;
    table.write(0, "1. 2. 3.")?;
    table.agree()?;
    for (who, place) in ["1", "2", "3"].into_iter().enumerate() {
        table.find(who, place)?;
        table.run(who, "caret.left", json!({}))?;
    }
    Ok(table)
}

#[test]
fn a_typing_step_goes_on_while_two_others_write() -> Done {
    let mut table = three_beside_each_other()?;
    all_at_once(&mut table)?;
    let [first, second, third] = WORDS;
    let whole = format!("{first}1. {second}2. {third}3.");
    assert_eq!(table.agree()?.trim_end(), whole);

    table.run(1, "edit.undo", json!({}))?;
    assert_eq!(table.agree()?.trim_end(), format!("{first}1. 2. {third}3."));
    table.run(0, "edit.undo", json!({}))?;
    assert_eq!(table.agree()?.trim_end(), format!("1. 2. {third}3."));
    table.run(1, "edit.redo", json!({}))?;
    table.run(0, "edit.redo", json!({}))?;
    assert_eq!(table.agree()?.trim_end(), whole);
    Ok(())
}

#[test]
fn a_typing_step_ends_when_the_caret_moves_or_after_a_rest() -> Done {
    for end in [("caret.docEnd", json!({})), ("office.rest", json!({}))] {
        let mut table = three_beside_each_other()?;
        table.run(2, "caret.docEnd", json!({}))?;
        for letter in ["o", "n", "e"] {
            table.write(2, letter)?;
            table.write(0, "x")?;
            table.settle()?;
        }
        table.run(2, end.0, end.1)?;
        for letter in ["t", "w", "o"] {
            table.write(2, letter)?;
            table.write(0, "x")?;
            table.settle()?;
        }
        table.run(2, "edit.undo", json!({}))?;
        assert_eq!(table.agree()?.trim_end(), "xxxxxx1. 2. 3.one");
        table.run(2, "edit.undo", json!({}))?;
        assert_eq!(table.agree()?.trim_end(), "xxxxxx1. 2. 3.");
        table.run(0, "edit.undo", json!({}))?;
        assert_eq!(table.agree()?.trim_end(), "1. 2. 3.");
        table.run(2, "edit.redo", json!({}))?;
        table.run(2, "edit.redo", json!({}))?;
        assert_eq!(table.agree()?.trim_end(), "1. 2. 3.onetwo");
    }
    Ok(())
}
