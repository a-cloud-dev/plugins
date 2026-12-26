mod people;

use people::{Done, NAME, PITCH, Table, has, slide};
use serde_json::{Value, json};

#[test]
fn two_write_in_one_text_box() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    let title = table.boxed(0, "The plan for spring", 10)?;
    table.agree()?;
    table.write(0, &title, json!([0, 4]), "bold ")?;
    table.write(1, &title, json!([0, 19]), " and summer")?;
    let all = table.agree()?;
    assert!(has(&all, "The bold plan for spring and summer"), "{all:?}");
    let own = table.run(1, "surface.places", json!({}))?["own"].take();
    assert_eq!(own[2]["caret"], json!([0, 35]));
    let seen = table.run(0, "surface.places", json!({ "others": [own] }))?;
    assert!(seen["others"][0]["caret"].is_array(), "{seen}");
    assert_eq!(
        seen["others"][0]["frames"].as_array().map(Vec::len),
        Some(1)
    );
    table.run(1, "text.insert", json!({ "text": "!" }))?;
    let all = table.agree()?;
    assert!(has(&all, "The bold plan for spring and summer!"), "{all:?}");
    Ok(())
}

#[test]
fn moving_a_shape_and_writing_in_it_go_together() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    let note = table.boxed(0, "one", 10)?;
    table.agree()?;
    table.run(
        0,
        "shape.setBounds",
        json!({ "id": note, "x": 400, "y": 20 }),
    )?;
    table.say(1, &note, "two")?;
    let all = table.agree()?;
    assert!(has(&all, "[4000.0, 200.0, 2000.0, 288.0]) two"), "{all:?}");
    Ok(())
}

#[test]
fn shapes_drawn_at_once_are_two_shapes() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    let first = table.boxed(0, "left", 10)?;
    let second = table.boxed(1, "right", 500)?;
    assert_eq!(first, second);
    let all = table.agree()?;
    assert!(has(&all, "left") && has(&all, "right"), "{all:?}");
    table.run(1, "text.edit", json!({ "end": true }))?;
    table.run(1, "text.insert", json!({ "text": " side" }))?;
    let all = table.agree()?;
    assert!(has(&all, "right side") && has(&all, " left"), "{all:?}");
    Ok(())
}

#[test]
fn slides_put_in_and_moved_at_once_are_all_there() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    let before = table.agree()?.len();
    table.run(0, "slide.new", json!({ "at": 1, "title": "From one" }))?;
    table.run(1, "slide.new", json!({ "at": 3, "title": "From two" }))?;
    table.run(1, "slide.move", json!({ "from": 5, "to": 0 }))?;
    let all = table.agree()?;
    assert!(all.len() > before, "{all:?}");
    assert!(has(&all, "From one") && has(&all, "From two"), "{all:?}");
    assert_eq!(all.iter().filter(|line| line.contains("From ")).count(), 2);
    table.run(0, "slide.go", slide(0))?;
    let shapes = table.shapes(0)?;
    table.say(0, &shapes[0], "Said by one")?;
    table.run(1, "slide.go", slide(0))?;
    table.run(1, "slide.hide", json!({}))?;
    let all = table.agree()?;
    assert!(all[0].contains("true"), "{all:?}");
    assert!(all[1].contains("Said by one"), "{all:?}");
    Ok(())
}

#[test]
fn grouping_does_not_lose_what_the_other_writes() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    let ids = [table.boxed(0, "a", 10)?, table.boxed(0, "b", 300)?];
    table.agree()?;
    table.run(0, "arrange.group", json!({ "ids": ids }))?;
    table.say(1, &ids[0], "written meanwhile")?;
    let all = table.agree()?;
    assert!(has(&all, "written meanwhile"), "{all:?}");
    assert_eq!(
        all.iter().filter(|line| line.contains("written")).count(),
        1
    );
    assert!(all.iter().any(|line| line.starts_with("  ")), "{all:?}");
    Ok(())
}

#[test]
fn rows_and_cells_of_one_table_go_together() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    let grid = table.run(0, "insert.table", json!({ "rows": 3, "cols": 2 }))?["id"].take();
    for row in 0..3 {
        let cell = json!({ "id": grid, "cell": [row, 0], "text": format!("row {row}") });
        table.run(0, "text.set", cell)?;
    }
    table.agree()?;
    table.run(0, "table.insertRowBelow", json!({ "id": grid, "row": 0 }))?;
    table.run(
        0,
        "text.set",
        json!({ "id": grid, "cell": [1, 0], "text": "new" }),
    )?;
    let cell = json!({ "id": grid, "cell": [1, 1], "text": "beside one" });
    table.run(1, "text.set", cell)?;
    let all = table.agree()?;
    assert!(
        has(&all, "row 0| ; new| ; row 1|beside one ; row 2|"),
        "{all:?}"
    );
    Ok(())
}

#[test]
fn undo_takes_back_only_what_i_did() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    let mine = table.boxed(0, "mine", 10)?;
    table.agree()?;
    table.boxed(1, "yours", 300)?;
    table.agree()?;
    table.say(0, &mine, "mine again")?;
    table.agree()?;
    table.run(0, "edit.undo", json!({}))?;
    table.run(0, "edit.undo", json!({}))?;
    let all = table.agree()?;
    assert!(has(&all, "yours") && !has(&all, "mine"), "{all:?}");
    table.run(0, "edit.redo", json!({}))?;
    table.run(0, "edit.redo", json!({}))?;
    let all = table.agree()?;
    assert!(has(&all, "yours") && has(&all, "mine again"), "{all:?}");
    Ok(())
}

fn keyed(key: &str) -> Value {
    json!({ "key": key, "mods": { "shift": false, "alt": false, "cmd": true } })
}

#[test]
fn undo_by_key_takes_back_all_i_typed_and_nothing_of_the_other() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    let note = table.boxed(0, "plan", 10)?;
    table.agree()?;
    table.run(0, "text.edit", json!({ "id": note, "end": true }))?;
    table.run(1, "text.edit", json!({ "id": note, "at": [0, 0] }))?;
    for letter in [" ", "f", "o", "r"] {
        table.run(0, "office.type", json!({ "text": letter }))?;
    }
    for letter in ["o", "u", "r", " "] {
        table.run(1, "office.type", json!({ "text": letter }))?;
    }
    let all = table.agree()?;
    assert!(has(&all, " Our Plan for"), "{all:?}");
    table.run(1, "office.key", keyed("z"))?;
    let all = table.agree()?;
    assert!(has(&all, " our Plan for"), "{all:?}");
    table.run(1, "office.key", keyed("z"))?;
    let all = table.agree()?;
    assert!(has(&all, " Plan for") && !has(&all, "ur Plan"), "{all:?}");
    table.run(1, "office.key", keyed("y"))?;
    table.run(1, "office.key", keyed("y"))?;
    table.run(0, "office.key", keyed("z"))?;
    table.run(0, "office.key", keyed("z"))?;
    let all = table.agree()?;
    assert!(has(&all, " Our plan") && !has(&all, "lan for"), "{all:?}");
    Ok(())
}

#[test]
fn pictures_reach_the_others() -> Done {
    let picture = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==";
    let mut table = Table::with(PITCH, 2)?;
    let params = json!({ "data": picture, "name": "dot.png", "rect": [10, 10, 50, 50] });
    table.run(0, "insert.picture", params)?;
    table.agree()?;
    table.run(1, "slide.duplicate", slide(0))?;
    let all = table.agree()?;
    let drawn = all
        .iter()
        .filter(|line| line.contains("[100.0, 100.0, 500.0, 500.0]"));
    assert_eq!(drawn.count(), 2);
    Ok(())
}

#[test]
fn who_reads_the_file_goes_on_with_the_others() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    table.run(0, "slide.new", json!({ "at": 2, "title": "Before" }))?;
    table.boxed(0, "drawn before", 10)?;
    table.agree()?;
    let bytes = table.people[0].agreed(NAME, false)?;
    table.join(&bytes)?;
    table.run(2, "slide.go", slide(2))?;
    table.boxed(2, "late", 300)?;
    table.run(1, "slide.move", json!({ "from": 2, "to": 0 }))?;
    let all = table.agree()?;
    assert!(has(&all, "late") && has(&all, "drawn before"), "{all:?}");
    let bytes = table.people[1].agreed(NAME, false)?;
    table.boxed(2, "not yet sent", 600)?;
    table.people[2].renew(NAME, &bytes, false)?;
    let all = table.agree()?;
    assert!(has(&all, "not yet sent"), "{all:?}");
    assert_eq!(all.iter().filter(|line| line.contains("late")).count(), 1);
    Ok(())
}

#[test]
fn a_file_saved_elsewhere_comes_in_beside_ones_own_work() -> Done {
    let mut table = Table::with(PITCH, 1)?;
    let mut other = Table::with(PITCH, 1)?;
    other.run(0, "slide.new", json!({ "at": 0, "title": "Elsewhere" }))?;
    let bytes = other.people[0].save(NAME)?;
    table.boxed(0, "here", 10)?;
    table.people[0].renew(NAME, &bytes, true)?;
    let all = table.agree()?;
    assert!(has(&all, "Elsewhere") && has(&all, "here"), "{all:?}");
    Ok(())
}

fn pointed(kind: &str, x: f64, y: f64) -> Value {
    json!({ "events": [{ "kind": kind, "x": x, "y": y, "mods": {}, "tol": 3.0 }] })
}

#[test]
fn a_shape_being_dragged_and_text_from_the_other_both_stay() -> Done {
    let mut table = Table::with(PITCH, 2)?;
    table.run(0, "slide.new", json!({ "at": 0, "layout": "Cover" }))?;
    let place = json!({ "name": "rect", "rect": [100, 100, 100, 100] });
    let shape = table.run(0, "shape.insert", place)?["id"].take();
    table.agree()?;
    table.run(1, "slide.go", slide(0))?;
    table.run(0, "office.point", pointed("down", 150.0, 150.0))?;
    table.run(0, "office.point", pointed("drag", 190.0, 150.0))?;
    table.say(1, &shape, "from the other")?;
    table.tell(1)?;
    table.run(0, "office.point", pointed("drag", 263.0, 157.0))?;
    table.run(0, "office.point", pointed("up", 263.0, 157.0))?;
    let all = table.agree()?;
    let line = all.iter().find(|line| line.contains("from the other"));
    let line = line.ok_or("the text is gone")?;
    assert!(!line.contains("Some([1000.0"), "{line}");
    table.run(0, "edit.undo", json!({}))?;
    let all = table.agree()?;
    let back = all.iter().find(|line| line.contains("from the other"));
    assert!(
        back.is_some_and(|line| line.contains("Some([1000.0, 1000.0")),
        "{all:?}"
    );
    Ok(())
}
