use crate::made::{act, ask, desk};
use pdf_editor::Desk;
use serde_json::{Value, json};

const BROWSER: &[u8] = include_bytes!("../../../docs/examples/report-browser.pdf");
const OFFICE: &[u8] = include_bytes!("../../../docs/examples/report-office.pdf");
const TIGHT: &[u8] = include_bytes!("../../../docs/examples/table-tight.pdf");
const LONG: &str = "Dach und Rinnen neu decken";

fn all(desk: &mut Desk) -> Vec<Value> {
    let content = ask(desk, json!({ "ask": "content", "page": 0 }));
    content["blocks"].as_array().unwrap().clone()
}

fn side(block: &Value, at: usize) -> f64 {
    block["box"][at].as_f64().unwrap()
}

fn held(desk: &mut Desk, text: &str) -> Value {
    let found = all(desk).into_iter().find(|block| block["text"] == text);
    found.unwrap_or_else(|| panic!("{text} is gone"))
}

fn write(desk: &mut Desk, from: &str, to: &str) {
    let block = held(desk, from)["block"].clone();
    act(
        desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": block, "text": to }),
    );
}

fn top(desk: &mut Desk, text: &str) -> f64 {
    side(&held(desk, text), 1)
}

#[test]
fn a_row_grows_with_its_text_and_moves_what_is_below() {
    let mut desk = desk(TIGHT.to_vec());
    let rows = ["Tore", "3.150 €", "Boden", "nur prüfen"];
    let before = rows.map(|text| top(&mut desk, text));
    let beside = held(&mut desk, "12.400 €");

    write(&mut desk, "Dach", LONG);

    let own = held(&mut desk, LONG);
    assert!(side(&own, 0) + side(&own, 2) < side(&beside, 0));
    let down = rows.map(|text| top(&mut desk, text));
    let by = down[0] - before[0];
    assert!(by > 20.0 && side(&own, 1) + side(&own, 3) < down[0]);
    for (now, then) in down.iter().zip(before) {
        assert!((now - then - by).abs() < 0.1);
    }
    assert_eq!(held(&mut desk, "12.400 €"), beside);
}

#[test]
fn a_row_grows_no_more_than_it_has_to() {
    let mut desk = desk(TIGHT.to_vec());
    let before = top(&mut desk, "Dach");

    write(&mut desk, "Betrag", "Betrag Holz");

    let by = top(&mut desk, "Dach") - before;
    assert!((10.0..24.0).contains(&by), "{by}");
}

#[test]
fn an_amount_with_a_word_breaks_before_its_neighbour() {
    let mut desk = desk(TIGHT.to_vec());
    let beside = "zwei Stück, dazu neue Griffe und Schlösser für beide";
    let beside = all(&mut desk)
        .into_iter()
        .find(|held| held["text"].as_str().unwrap().replace('\n', " ") == beside)
        .unwrap();

    write(&mut desk, "3.150 €", "3.150 neu €");

    let own = held(&mut desk, "3.150 neu €");
    assert!(side(&own, 0) + side(&own, 2) < side(&beside, 0));
    assert!(
        all(&mut desk)
            .iter()
            .any(|held| held["box"] == beside["box"])
    );
}

#[test]
fn a_grown_row_is_one_step_back() {
    let mut desk = desk(TIGHT.to_vec());
    let before = all(&mut desk);

    write(&mut desk, "Dach", LONG);
    desk.undo().unwrap();

    assert_eq!(all(&mut desk), before);
}

#[test]
fn the_text_after_the_table_moves_as_a_whole() {
    for file in [BROWSER, OFFICE] {
        let mut desk = desk(file.to_vec());
        let place = |desk: &mut Desk, start: &str| {
            let block = all(desk)
                .into_iter()
                .find(|held| held["text"].as_str().unwrap().starts_with(start));
            block.unwrap()["box"].clone()
        };
        let starts = ["Mittig", "In der rechten", "Siehe"];
        let before = starts.map(|start| place(&mut desk, start));

        write(&mut desk, "Tore", "Tore links und rechts am Steg");

        let after = starts.map(|start| place(&mut desk, start));
        let by = after[0][1].as_f64().unwrap() - before[0][1].as_f64().unwrap();
        assert!(by > 40.0);
        for (now, then) in after.iter().zip(&before) {
            let gone = |at: usize| now[at].as_f64().unwrap() - then[at].as_f64().unwrap();
            assert!((gone(1) - by).abs() < 0.1 && gone(0).abs() < 0.1 && gone(3).abs() < 0.1);
        }
    }
}

fn blocked(order: Value) {
    let mut desk = desk(TIGHT.to_vec());
    act(&mut desk, order);
    let before = top(&mut desk, "Tore");
    let tall = side(&held(&mut desk, "Dach"), 3);

    write(&mut desk, "Dach", LONG);

    assert!((top(&mut desk, "Tore") - before).abs() < 0.01);
    assert!((side(&held(&mut desk, LONG), 3) - tall).abs() < 1.0);
}

#[test]
fn a_field_below_keeps_the_row_as_it_is() {
    blocked(
        json!({ "on": "form", "do": "add", "page": 0, "area": [20, 160, 80, 14], "kind": { "as": "text" }, "name": "Name" }),
    );
}

#[test]
fn a_page_without_room_keeps_the_row_as_it_is() {
    let area = json!([20, 785, 200, 20]);
    let mut desk = desk(TIGHT.to_vec());
    for level in (150..785).step_by(12) {
        act(
            &mut desk,
            json!({ "on": "content", "do": "addText", "page": 0, "area": [20, level, 200, 20], "text": "Zeile", "letters": { "size": 10 } }),
        );
    }
    act(
        &mut desk,
        json!({ "on": "content", "do": "addText", "page": 0, "area": area, "text": "Fuß", "letters": { "size": 10 } }),
    );
    let before = top(&mut desk, "Tore");

    write(&mut desk, "Dach", LONG);

    assert!((top(&mut desk, "Tore") - before).abs() < 0.01);
}

#[test]
fn a_grown_row_grows_on_and_closes_up_again() {
    let mut desk = desk(TIGHT.to_vec());
    let plain = top(&mut desk, "Tore");
    write(&mut desk, "Dach", LONG);
    let grown = top(&mut desk, "Tore");
    let more = "Dach und Rinnen neu decken und alle Balken streichen";

    write(&mut desk, LONG, more);
    let own = held(&mut desk, more);
    let most = top(&mut desk, "Tore");
    write(&mut desk, more, LONG);
    let back = top(&mut desk, "Tore");
    write(&mut desk, LONG, "Dach");

    assert!(most > grown + 20.0 && side(&own, 1) + side(&own, 3) < most);
    assert!((back - grown).abs() < 1.0);
    assert!((top(&mut desk, "Tore") - plain).abs() < 2.0);
}

#[test]
fn a_row_never_closes_over_its_other_cells() {
    let mut desk = desk(TIGHT.to_vec());
    let below = top(&mut desk, "Boden");

    write(&mut desk, "Tore", "Tore und Riegel und Griffe richten");
    let grown = top(&mut desk, "Boden");
    write(&mut desk, "Tore und Riegel und Griffe richten", "Tore");

    assert!(grown >= below);
    assert!((top(&mut desk, "Boden") - below).abs() < 2.0);
}

fn starting(desk: &mut Desk, start: &str) -> Value {
    let found = all(desk).into_iter();
    let mut found = found.filter(|held| held["text"].as_str().unwrap().starts_with(start));
    found.next().unwrap()
}

#[test]
fn a_longer_paragraph_pushes_the_page_down() {
    for (file, own, below) in [
        (BROWSER, "das Dach", ["1. Was", "Summe", "Siehe"]),
        (BROWSER, "In der linken", ["Siehe", "Siehe", "Siehe"]),
        (
            OFFICE,
            "Mittig",
            ["In der linken", "In der rechten", "Siehe"],
        ),
    ] {
        let mut desk = desk(file.to_vec());
        let text = starting(&mut desk, own)["text"]
            .as_str()
            .unwrap()
            .to_owned();
        let tall = side(&starting(&mut desk, own), 3);
        let before = below.map(|start| side(&starting(&mut desk, start), 1));
        let more = " Und noch ein Satz, der den Absatz um mindestens eine ganze Zeile länger macht, als er es vorher gewesen ist.";

        write(&mut desk, &text, &format!("{text}{more}"));

        let by = side(&starting(&mut desk, own), 3) - tall;
        assert!(by > 10.0);
        for (start, then) in below.iter().zip(before) {
            let gone = side(&starting(&mut desk, start), 1) - then;
            assert!((gone - by).abs() < 1.5, "{start}: {gone} {by}");
        }
        desk.undo().unwrap();
        assert!((side(&starting(&mut desk, below[2]), 1) - before[2]).abs() < 0.01);
    }
}
