use super::{Done, PITCH, Table, has};
use serde_json::json;

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % sides as u64).unwrap_or(0)
    }

    fn text(&mut self) -> String {
        let letter = |_| ['1', '1', '2', '\n', ';'][self.roll(5)];
        (0..14).map(letter).collect()
    }
}

#[test]
fn who_writes_beside_lines_that_are_alike_stays_in_their_own() -> Done {
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
    for round in 0..60 {
        let mut table = Table::with(PITCH, 2)?;
        let shape = table.boxed(0, "\n7\n", 10)?;
        table.tell(0)?;
        for (who, place) in [json!([0, 0]), json!([2, 0])].into_iter().enumerate() {
            table.run(who, "text.edit", json!({ "id": shape, "at": place }))?;
        }
        let texts = [dice.text(), dice.text()];
        let mut left = texts.each_ref().map(|text| text.chars());
        while left.iter().any(|text| !text.as_str().is_empty()) {
            let who = dice.roll(2);
            if dice.roll(5) < 2 {
                table.tell(who)?;
            } else if let Some(letter) = left[who].next() {
                table.run(who, "text.insert", json!({ "text": letter }))?;
            }
        }
        let all = table.agree()?;
        let whole = texts.join("\n7\n").replace('\n', "/");
        assert!(has(&all, &format!(" {whole}")), "{round} {whole} {all:?}");
    }
    Ok(())
}

#[test]
fn who_writes_in_a_table_stays_in_their_cell_when_a_row_and_a_column_come_before() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    let grid = table.run(0, "insert.table", json!({ "rows": 2, "cols": 2 }))?["id"].take();
    for (row, words) in [["a", "b"], ["c", "d"]].into_iter().enumerate() {
        for (col, word) in words.into_iter().enumerate() {
            let cell = json!({ "id": grid, "cell": [row, col], "at": [0, 0] });
            table.run(0, "text.edit", cell)?;
            table.run(0, "text.insert", json!({ "text": word }))?;
        }
    }
    table.tell(0)?;
    let cell = json!({ "id": grid, "cell": [1, 1], "at": [0, 1] });
    table.run(1, "text.edit", cell)?;
    table.run(1, "text.insert", json!({ "text": "1" }))?;
    let place = json!({ "id": grid, "row": 0 });
    table.run(0, "table.insertRowAbove", place)?;
    table.tell(0)?;
    table.run(1, "text.insert", json!({ "text": "2" }))?;
    let place = json!({ "id": grid, "col": 0 });
    table.run(0, "table.insertColumnLeft", place)?;
    table.tell(0)?;
    table.run(1, "text.insert", json!({ "text": "3" }))?;
    let all = table.agree()?;
    assert!(has(&all, "|| ; |a|b ; |c|d123"), "{all:?}");
    Ok(())
}
