use crate::made::{act, again, ask, desk};
use pdf_editor::Desk;
use serde_json::{Value, json};

const BROWSER: &[u8] = include_bytes!("../../../docs/examples/report-browser.pdf");
const OFFICE: &[u8] = include_bytes!("../../../docs/examples/report-office.pdf");
const TIGHT: &[u8] = include_bytes!("../../../docs/examples/table-tight.pdf");
const NOTE: &str = "ohne Gerüst, das der Verein selbst stellt";

fn all(desk: &mut Desk) -> Vec<Value> {
    let content = ask(desk, json!({ "ask": "content", "page": 0 }));
    content["blocks"].as_array().unwrap().clone()
}

fn held(desk: &mut Desk, text: &str) -> Value {
    let all = all(desk);
    let found = all.iter().find(|block| block["text"] == text);
    found
        .unwrap_or_else(|| panic!("{text} in {all:#?}"))
        .clone()
}

fn side(block: &Value, at: usize) -> f64 {
    block["box"][at].as_f64().unwrap()
}

fn write(desk: &mut Desk, from: &str, to: &str) {
    let block = held(desk, from)["block"].clone();
    act(
        desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": block, "text": to }),
    );
}

#[test]
fn a_changed_cell_leaves_its_neighbours_alone() {
    for file in [BROWSER, OFFICE] {
        let mut desk = desk(file.to_vec());
        let before = all(&mut desk).len();
        let (price, note) = (held(&mut desk, "12.400,00 €"), held(&mut desk, NOTE));

        write(&mut desk, "Dach", "Dächer");
        write(&mut desk, "Tore", "Tür");

        let mut later = again(&desk);
        assert_eq!(held(&mut later, "12.400,00 €")["box"], price["box"]);
        assert_eq!(held(&mut later, NOTE)["box"], note["box"]);
        held(&mut later, "Dächer");
        held(&mut later, "Tür");
        assert_eq!(all(&mut later).len(), before);
    }
}

#[test]
fn a_number_set_to_the_right_stays_at_the_right() {
    let mut desk = desk(BROWSER.to_vec());
    let before = held(&mut desk, "3.150,00 €");

    write(&mut desk, "3.150,00 €", "103.150,00 €");

    let after = held(&mut desk, "103.150,00 €");
    let ends = |block: &Value| side(block, 0) + side(block, 2);
    assert!((ends(&after) - ends(&before)).abs() < 0.5);
    assert!(side(&after, 0) < side(&before, 0) - 5.0);
    desk.undo().unwrap();
    assert_eq!(held(&mut desk, "3.150,00 €"), before);
}

#[test]
fn a_number_set_to_the_left_grows_to_the_right() {
    let mut desk = desk(OFFICE.to_vec());
    let before = held(&mut desk, "3.150,00 €");
    let next = held(&mut desk, "zwei Stück");

    write(&mut desk, "3.150,00 €", "4.150,00 €");

    let after = held(&mut desk, "4.150,00 €");
    assert!((side(&after, 0) - side(&before, 0)).abs() < 0.1);
    assert_eq!(held(&mut desk, "zwei Stück")["box"], next["box"]);
}

#[test]
fn a_list_mark_stays_with_its_entry() {
    let mut desk = desk(OFFICE.to_vec());

    held(&mut desk, "1. Angebote einholen");
    held(&mut desk, "• Tore richten");
}

#[test]
fn a_cell_that_is_as_wide_as_another_still_keeps_its_right_edge() {
    let mut desk = desk(BROWSER.to_vec());
    let before = held(&mut desk, "12.400,00 €");

    write(&mut desk, "12.400,00 €", "112.400,00 €");

    let after = held(&mut desk, "112.400,00 €");
    let ends = |block: &Value| side(block, 0) + side(block, 2);
    assert!((ends(&after) - ends(&before)).abs() < 0.5);
    held(&mut desk, "ohne Gerüst, das der Verein selbst stellt");
}

#[test]
fn a_full_cell_leaves_the_other_rows_apart() {
    let mut desk = desk(OFFICE.to_vec());

    write(&mut desk, "12.400,00 €", "112.400,00 €");

    held(&mut desk, "3.150,00 €");
    held(&mut desk, "zwei Stück");
}

#[test]
fn a_longer_list_entry_pushes_the_next_ones_down() {
    let mut desk = desk(OFFICE.to_vec());
    let next = held(&mut desk, "• Tore richten");
    let after = held(&mut desk, "• Boden prüfen");
    let number = held(&mut desk, "1. Angebote einholen");
    let first = all(&mut desk)
        .into_iter()
        .find(|block| block["text"].as_str().unwrap().starts_with("• Dach"))
        .unwrap();
    let text = first["text"].as_str().unwrap().to_owned();
    let longer = format!("{text}, und weil das Holz im Winter mehr kostet als im Herbst");

    write(&mut desk, &text, &longer);

    let step = side(&held(&mut desk, "• Tore richten"), 1) - side(&next, 1);
    assert!((12.0..16.0).contains(&step), "{step}");
    let other = side(&held(&mut desk, "• Boden prüfen"), 1) - side(&after, 1);
    assert!((other - step).abs() < 0.1);
    let moved = held(&mut desk, "1. Angebote einholen");
    assert!((side(&moved, 1) - side(&number, 1) - step).abs() < 0.1);
    assert!((side(&moved, 0) - side(&number, 0)).abs() < 0.1);
    assert!((side(&moved, 2) - side(&number, 2)).abs() < 0.1);

    write(&mut desk, &longer, &text);
    let back = side(&held(&mut desk, "• Tore richten"), 1) - side(&next, 1);
    assert!(back.abs() < 0.5, "{back}");
    desk.undo().unwrap();
    desk.undo().unwrap();
    assert_eq!(held(&mut desk, "• Tore richten"), next);
}

#[test]
fn the_words_of_a_list_entry_stay_where_they_are() {
    let mut desk = desk(OFFICE.to_vec());
    let before = held(&mut desk, "2. Vergleichen und dem Vorstand vorlegen");

    write(
        &mut desk,
        "2. Vergleichen und dem Vorstand vorlegen",
        "2. Vergleichen und dem Vorstand vorlegem",
    );
    write(
        &mut desk,
        "2. Vergleichen und dem Vorstand vorlegem",
        "2. Vergleichen und dem Vorstand vorlegen",
    );

    let after = held(&mut desk, "2. Vergleichen und dem Vorstand vorlegen");
    assert!((side(&after, 0) - side(&before, 0)).abs() < 0.1);
    assert!((side(&after, 2) - side(&before, 2)).abs() < 0.5);
}

#[test]
fn a_cell_that_runs_over_the_next_one_stays_a_field_of_its_own() {
    for report in [BROWSER, OFFICE] {
        let mut desk = desk(report.to_vec());

        write(&mut desk, "Tore", "Tore etwas");

        held(&mut desk, "Tore etwas");
        write(&mut desk, "3.150,00 €", "4.150,00 €");
        held(&mut desk, "Tore etwas");
        held(&mut desk, "4.150,00 €");
    }
}

#[test]
fn many_changes_in_a_row_keep_the_table_and_the_list() {
    let mut desk = desk(OFFICE.to_vec());
    let first = "• Dach decken und die Rinnen erneuern, bevor der Frost kommt, denn danach ist es zu spät dafür";
    let low = side(&held(&mut desk, "• Boden prüfen"), 1);

    write(&mut desk, "12.400,00 €", "112.400,00 €");
    write(&mut desk, "Tore", "Tore neu");
    write(&mut desk, "• Tore richten", "• Tore richten und streichen");
    let longer = format!("{first}, und weil das Holz im Winter mehr kostet als im Herbst");
    write(&mut desk, first, &longer);

    held(&mut desk, "Summe");
    held(&mut desk, "15.550,00 €");
    let step = side(&held(&mut desk, "• Boden prüfen"), 1) - low;
    assert!((12.0..16.0).contains(&step), "{step}");
}

#[test]
fn a_heading_that_fills_its_column_stays_a_field_of_its_own() {
    for report in [BROWSER, OFFICE] {
        let mut desk = desk(report.to_vec());

        write(&mut desk, "Arbeit", "Arbeit neu");

        held(&mut desk, "Arbeit neu");
        held(&mut desk, "Betrag");
        write(&mut desk, "Arbeit neu", "Arbeit");
        held(&mut desk, "Arbeit");
    }
}

#[test]
fn a_cell_wraps_where_its_row_has_room() {
    let mut desk = desk(TIGHT.to_vec());
    let around = ["3.150 €", "Boden", "Dach", "nur prüfen"];
    let before = around.map(|text| held(&mut desk, text));
    let plain = held(&mut desk, "Tore");

    write(&mut desk, "Tore", "Tore links und rechts");

    let wrapped = held(&mut desk, "Tore links und rechts");
    assert!(side(&wrapped, 0) + side(&wrapped, 2) < side(&before[0], 0));
    assert!(side(&wrapped, 3) > side(&plain, 3) * 1.5);
    assert!((side(&wrapped, 1) - side(&plain, 1)).abs() < 1.0);
    assert_eq!(around.map(|text| held(&mut desk, text)), before);
    write(
        &mut desk,
        "Tore links und rechts",
        "Tore links und rechts am Steg",
    );
    let more = held(&mut desk, "Tore links und rechts am Steg");
    assert!(side(&more, 0) + side(&more, 2) < side(&before[0], 0));
    write(&mut desk, "Tore links und rechts am Steg", "Tore");
    let back = held(&mut desk, "Tore");
    assert!((side(&back, 1) - side(&plain, 1)).abs() < 1.0);
    assert!((side(&back, 3) - side(&plain, 3)).abs() < 1.0);
}

#[test]
fn a_cell_without_room_below_stays_in_one_row() {
    let mut desk = desk(TIGHT.to_vec());
    let below = held(&mut desk, "Tore");
    let tall = side(&held(&mut desk, "Dach"), 3);

    write(&mut desk, "Dach", "Dach und Rinnen decken");

    assert!((side(&held(&mut desk, "Dach und Rinnen decken"), 3) - tall).abs() < 1.0);
    assert_eq!(held(&mut desk, "Tore"), below);
}

#[test]
fn a_number_is_never_broken_into_rows() {
    let mut desk = desk(TIGHT.to_vec());
    let tall = side(&held(&mut desk, "3.150 €"), 3);

    write(&mut desk, "3.150 €", "1 123 456 783.150 €");

    assert!((side(&held(&mut desk, "1 123 456 783.150 €"), 3) - tall).abs() < 1.0);
}

#[test]
fn a_heading_in_the_middle_never_grows_into_its_neighbour() {
    for file in [BROWSER, OFFICE] {
        let mut desk = desk(file.to_vec());
        let before = held(&mut desk, "Arbeit");

        write(&mut desk, "Betrag", "Betrag neu");

        held(&mut desk, "Betrag neu");
        assert_eq!(held(&mut desk, "Arbeit")["box"], before["box"]);
    }
}

#[test]
fn a_text_never_grows_to_the_left_over_its_neighbour() {
    for first in ["Tore", "Tore links"] {
        let mut desk = desk(OFFICE.to_vec());
        write(&mut desk, "Tore", first);
        let before = held(&mut desk, "zwei Stück");

        write(&mut desk, "zwei Stück", "zwei Stück neu");

        let after = held(&mut again(&desk), "zwei Stück neu");
        assert!((side(&after, 0) - side(&before, 0)).abs() < 1.0);
        held(&mut desk, "3.150,00 €");
    }
}
