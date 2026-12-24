use gridcraft_engine::io::open_bytes_with_password;
use office_grid::Editor;
use serde_json::{Value, json};

const BUDGET: &[u8] = include_bytes!("../../../../plugins/office/templates/budget-en.xlsx");
const BLANK: &[u8] = include_bytes!("../../../../plugins/office/templates/blank-de.xlsx");
const NAME: &str = "shared.xlsx";

type Done = Result<(), String>;

struct Table {
    people: Vec<Editor>,
}

impl Table {
    fn with(bytes: &[u8], people: usize) -> Result<Self, String> {
        let mut table = Self { people: Vec::new() };
        for _ in 0..people {
            table.join(bytes)?;
        }
        Ok(table)
    }

    fn join(&mut self, bytes: &[u8]) -> Done {
        let mut editor = Editor::open(NAME, bytes, None)?;
        editor.run("room.start", &json!({}))?;
        self.people.push(editor);
        Ok(())
    }

    fn run(&mut self, who: usize, id: &str, params: Value) -> Result<Value, String> {
        let done = self.people[who].run(id, &params);
        Ok(done.map_err(|error| format!("{id} {params}: {error}"))?["value"].take())
    }

    fn put(&mut self, who: usize, cell: &str, input: &str) -> Done {
        self.run(who, "cell.set", json!({ "cell": cell, "input": input }))?;
        Ok(())
    }

    fn tell(&mut self, who: usize) -> Result<bool, String> {
        let change = self.run(who, "room.mine", json!({}))?.to_string();
        let mut change: Value = serde_json::from_str(&change).map_err(|error| error.to_string())?;
        if change.is_null() {
            return Ok(false);
        }
        for other in 0..self.people.len() {
            change["own"] = json!(other == who);
            self.run(other, "room.take", change.clone())
                .map_err(|error| format!("{who} to {other}: {error}"))?;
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
            let left = self.run(who, "room.mine", json!({}))?;
            assert!(left.is_null(), "{who} still says {left}");
        }
        Ok(())
    }

    fn agree(&mut self) -> Result<Vec<String>, String> {
        self.settle()?;
        let first = told(&self.people[0].save(NAME)?)?;
        for person in &mut self.people {
            assert_eq!(told(&person.save(NAME)?)?, first);
            assert_eq!(told(&person.agreed(NAME, false)?)?, first);
        }
        Ok(first)
    }
}

fn told(bytes: &[u8]) -> Result<Vec<String>, String> {
    let (book, _) =
        open_bytes_with_password(NAME, bytes, None).map_err(|error| error.to_string())?;
    let mut out = Vec::new();
    for sheet in &book.sheets {
        for (at, cell) in sheet.cells.iter() {
            let style = book.styles.get(cell.style);
            let look = (style.font.bold, style.font.italic, style.num_fmt.as_str());
            let formula = cell.formula.as_ref().map(|formula| &formula.text);
            let place = format!("{}!{}", sheet.name, at.a1());
            out.push(match formula {
                Some(formula) => format!("{place}={formula} is {:?} {look:?}", cell.value),
                None => format!("{place} {:?} {look:?}", cell.value),
            });
        }
        let charts: Vec<_> = sheet.charts.iter().map(|one| one.id).collect();
        let tables: Vec<_> = sheet.tables.iter().map(|one| &one.name).collect();
        let merges: Vec<_> = sheet.merges.iter().map(|one| one.a1()).collect();
        let notes: Vec<_> = sheet
            .comments
            .iter()
            .map(|(at, one)| (at.a1(), &one.text))
            .collect();
        out.push(format!(
            "{} {charts:?} {tables:?} {merges:?} {notes:?}",
            sheet.name
        ));
    }
    for name in book.names.iter() {
        out.push(format!("{} {:?} {}", name.name, name.scope, name.formula));
    }
    Ok(out)
}

fn has(all: &[String], start: &str) -> bool {
    all.iter().any(|line| line.starts_with(start))
}

#[test]
fn numbers_of_both_reach_the_sum_of_both() -> Done {
    let mut table = Table::with(BLANK, 2)?;
    table.put(0, "A3", "=SUM(A1:A2)")?;
    table.agree()?;
    table.put(0, "A1", "0.1")?;
    table.put(1, "A2", "0.2")?;
    let all = table.agree()?;
    assert!(
        has(
            &all,
            "Tabelle1!A3=SUM(A1:A2) is Number(0.30000000000000004)"
        ),
        "{all:?}"
    );
    Ok(())
}

#[test]
fn format_and_number_of_one_cell_go_together() -> Done {
    let mut table = Table::with(BLANK, 2)?;
    table.put(0, "B2", "1")?;
    table.agree()?;
    table.put(0, "B2", "7")?;
    table.run(1, "selection.set", json!({ "range": "B2" }))?;
    table.run(1, "home.bold", json!({}))?;
    table.run(0, "selection.set", json!({ "range": "C2" }))?;
    table.put(0, "C2", "x")?;
    table.run(0, "home.italic", json!({}))?;
    let all = table.agree()?;
    assert!(has(&all, "Tabelle1!B2 Number(7.0) (true, false"), "{all:?}");
    assert!(has(&all, "Tabelle1!C2 Text(\"x\") (false, true"), "{all:?}");
    Ok(())
}

#[test]
fn a_row_put_in_by_one_moves_what_the_other_writes_below() -> Done {
    let mut table = Table::with(BLANK, 2)?;
    for (cell, input) in [("A1", "1"), ("A2", "2"), ("A3", "3"), ("A4", "=SUM(A1:A3)")] {
        table.put(0, cell, input)?;
    }
    table.agree()?;
    table.run(0, "home.insertRows", json!({ "rows": "2:2" }))?;
    table.put(1, "A3", "30")?;
    table.put(1, "B4", "=A3*2")?;
    table.run(1, "selection.set", json!({ "range": "B4" }))?;
    let all = table.agree()?;
    assert!(has(&all, "Tabelle1!A4 Number(30.0)"), "{all:?}");
    assert!(has(&all, "Tabelle1!B5=A4*2 is Number(60.0)"), "{all:?}");
    assert!(
        has(&all, "Tabelle1!A5=SUM(A1:A4) is Number(33.0)"),
        "{all:?}"
    );
    let place = table.run(1, "surface.places", json!({}))?;
    assert_eq!(place["own"][1], json!([4, 1]));
    Ok(())
}

#[test]
fn rows_and_columns_of_both_are_all_there() -> Done {
    let mut table = Table::with(BLANK, 2)?;
    for row in 1..9 {
        table.put(0, &format!("A{row}"), &format!("name {row}"))?;
        table.put(0, &format!("B{row}"), &format!("={row}+1"))?;
        table.put(0, &format!("C{row}"), &format!("=B{row}*2"))?;
    }
    table.agree()?;
    table.run(0, "home.insertRows", json!({ "rows": "3:4" }))?;
    table.put(0, "A3", "new")?;
    table.run(1, "home.deleteRows", json!({ "rows": "6:6" }))?;
    table.put(1, "A7", "changed")?;
    let all = table.agree()?;
    assert!(has(&all, "Tabelle1!A3 Text(\"new\")"), "{all:?}");
    assert!(has(&all, "Tabelle1!A7 Text(\"name 5\")"), "{all:?}");
    assert!(has(&all, "Tabelle1!A9 Text(\"changed\")"), "{all:?}");
    assert!(has(&all, "Tabelle1!C9=B9*2 is Number(18.0)"), "{all:?}");
    table.run(0, "home.insertColumns", json!({ "cols": "B:B" }))?;
    table.put(1, "C1", "=B1*3")?;
    let all = table.agree()?;
    assert!(has(&all, "Tabelle1!D1=C1*3 is Number(6.0)"), "{all:?}");
    Ok(())
}

#[test]
fn undo_takes_back_only_what_i_did() -> Done {
    let mut table = Table::with(BLANK, 2)?;
    table.put(0, "A1", "1")?;
    table.agree()?;
    table.put(1, "A2", "2")?;
    table.agree()?;
    table.put(0, "A3", "=A1+A2")?;
    table.agree()?;
    table.run(0, "edit.undo", json!({}))?;
    let all = table.agree()?;
    assert!(
        has(&all, "Tabelle1!A2") && !has(&all, "Tabelle1!A3"),
        "{all:?}"
    );
    table.run(1, "edit.undo", json!({}))?;
    let all = table.agree()?;
    assert!(
        has(&all, "Tabelle1!A1") && !has(&all, "Tabelle1!A2"),
        "{all:?}"
    );
    table.run(1, "edit.redo", json!({}))?;
    table.run(0, "edit.redo", json!({}))?;
    let all = table.agree()?;
    assert!(has(&all, "Tabelle1!A3=A1+A2 is Number(3.0)"), "{all:?}");
    Ok(())
}

#[test]
fn undoing_a_row_keeps_what_the_other_wrote_below_it() -> Done {
    let mut table = Table::with(BLANK, 2)?;
    for row in 1..6 {
        table.put(0, &format!("A{row}"), &format!("line {row}"))?;
    }
    table.agree()?;
    table.run(0, "home.insertRows", json!({ "rows": "2:2" }))?;
    table.agree()?;
    table.put(1, "B5", "theirs")?;
    table.agree()?;
    table.run(0, "edit.undo", json!({}))?;
    let all = table.agree()?;
    assert!(has(&all, "Tabelle1!A4 Text(\"line 4\")"), "{all:?}");
    assert!(has(&all, "Tabelle1!B4 Text(\"theirs\")"), "{all:?}");
    Ok(())
}

#[test]
fn sheets_charts_and_tables_made_at_once_stay_two() -> Done {
    let mut table = Table::with(BUDGET, 2)?;
    table.agree()?;
    for who in 0..2 {
        table.run(who, "home.insertSheet", json!({}))?;
        table.put(who, "A1", &format!("Head {who}"))?;
        table.put(who, "A2", &format!("{who}"))?;
        table.put(who, "B1", "=A2+1")?;
        table.run(who, "insert.table", json!({ "range": "A1:A2" }))?;
        table.run(
            who,
            "insert.chart",
            json!({ "range": "A1:A2", "kind": "column" }),
        )?;
    }
    let all = table.agree()?;
    assert!(has(&all, "Sheet1!A1 Text(\"Head 0\")"), "{all:?}");
    assert!(has(&all, "Sheet2!A1 Text(\"Head 1\")"), "{all:?}");
    let names: Vec<_> = all
        .iter()
        .filter(|line| line.contains("[\"Table"))
        .collect();
    assert_eq!(names.len(), 2);
    assert_ne!(names[0].split(' ').nth(2), names[1].split(' ').nth(2));
    Ok(())
}

#[test]
fn who_reads_the_file_goes_on_with_the_others() -> Done {
    let mut table = Table::with(BUDGET, 2)?;
    table.put(0, "A30", "before")?;
    table.agree()?;
    let bytes = table.people[0].agreed(NAME, false)?;
    table.join(&bytes)?;
    table.put(2, "A31", "late")?;
    table.run(1, "home.insertRows", json!({ "rows": "4:4" }))?;
    let all = table.agree()?;
    assert!(
        all.iter().any(|line| line.contains("!A32 Text(\"late\")")),
        "{all:?}"
    );
    Ok(())
}

#[test]
fn a_file_saved_elsewhere_comes_in_beside_ones_own_work() -> Done {
    let mut table = Table::with(BUDGET, 1)?;
    let mut other = Table::with(BUDGET, 1)?;
    other.put(0, "A40", "elsewhere")?;
    let bytes = other.people[0].save(NAME)?;
    table.put(0, "A41", "here")?;
    table.people[0].renew(NAME, &bytes, true)?;
    let all = table.agree()?;
    assert!(
        all.iter()
            .any(|line| line.contains("!A40 Text(\"elsewhere\")")),
        "{all:?}"
    );
    assert!(
        all.iter().any(|line| line.contains("!A41 Text(\"here\")")),
        "{all:?}"
    );
    Ok(())
}

struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % sides
    }
}

fn act(table: &mut Table, dice: &mut Dice, who: usize) -> bool {
    let (row, col) = (
        1 + dice.roll(14),
        char::from(b'A' + u8::try_from(dice.roll(6)).unwrap_or(0)),
    );
    let cell = format!("{col}{row}");
    let (id, params) = match dice.roll(16) {
        0 => ("home.insertRows", json!({ "rows": format!("{row}:{row}") })),
        1 => ("home.deleteRows", json!({ "rows": format!("{row}:{row}") })),
        2 => (
            "home.insertColumns",
            json!({ "cols": format!("{col}:{col}") }),
        ),
        3 => (
            "home.deleteColumns",
            json!({ "cols": format!("{col}:{col}") }),
        ),
        4 => ("edit.undo", json!({})),
        5 => ("edit.redo", json!({})),
        6 => ("home.bold", json!({ "range": cell })),
        7 => (
            "cell.set",
            json!({ "cell": cell, "input": format!("=SUM(A1:B{row})") }),
        ),
        8 => ("home.insertSheet", json!({})),
        9 => (
            "home.mergeCells",
            json!({ "range": format!("{cell}:G{row}") }),
        ),
        _ => (
            "cell.set",
            json!({ "cell": cell, "input": dice.roll(1000).to_string() }),
        ),
    };
    table.people[who].run(id, &params).is_ok()
}

#[test]
fn whatever_three_people_do_at_once_ends_in_one_workbook() -> Done {
    for seed in 1..25 {
        let mut dice = Dice(seed);
        let mut table = Table::with(if seed % 2 == 0 { BUDGET } else { BLANK }, 3)?;
        let mut done = 0;
        for _ in 0..40 {
            let who = usize::try_from(dice.roll(3)).unwrap_or(0);
            done += u32::from(act(&mut table, &mut dice, who));
            if dice.roll(3) == 0 {
                let who = usize::try_from(dice.roll(3)).unwrap_or(0);
                table
                    .tell(who)
                    .map_err(|error| format!("seed {seed}: {error}"))?;
            }
        }
        table
            .agree()
            .map_err(|error| format!("seed {seed}: {error}"))?;
        assert!(done > 25, "only {done} of 40 commands ran");
    }
    Ok(())
}
