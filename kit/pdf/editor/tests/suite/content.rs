use crate::made::{act, again, ask, desk, found, pages};
use pdf_editor::Desk;
use serde_json::json;

#[test]
fn words_on_the_page_are_changed() {
    let mut desk = desk(pages(&["The rent is 900 euro"]));
    let content = ask(&mut desk, json!({ "ask": "content", "page": 0 }));
    assert_eq!(content["blocks"][0]["text"], "The rent is 900 euro");
    act(
        &mut desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": 0, "text": "The rent is 950 euro" }),
    );
    let mut again = again(&desk);
    assert_eq!(found(&mut again, 0, "950 euro").len(), 1);
    assert_eq!(found(&mut again, 0, "900").len(), 0);
}

#[test]
fn text_and_links_are_added_where_they_were_drawn() {
    let mut desk = desk(pages(&["One"]));
    let order = json!({ "on": "content", "do": "addText", "page": 0, "area": [100, 200, 200, 30], "text": "Placed", "letters": { "size": 16 } });
    act(&mut desk, order);
    let boxes = found(&mut desk, 0, "Placed");
    let top = boxes[0][1].as_f64().unwrap();
    assert!((195.0..225.0).contains(&top), "{top}");
    let link = json!({ "on": "content", "do": "addLink", "page": 0, "area": [100, 200, 60, 20], "to": { "url": "https://example.com/" } });
    let answer = act(&mut desk, link);
    assert_eq!(
        answer["view"]["links"][0]["to"]["url"],
        "https://example.com/"
    );
}

#[test]
fn an_emptied_text_and_a_removed_picture_are_gone() {
    let mut desk = desk(crate::redaction::picture());
    let content = ask(&mut desk, json!({ "ask": "content", "page": 0 }));
    assert_eq!(content["blocks"].as_array().unwrap().len(), 1);
    assert_eq!(content["pictures"].as_array().unwrap().len(), 1);
    act(
        &mut desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": 0, "text": "" }),
    );
    act(
        &mut desk,
        json!({ "on": "content", "do": "picture", "page": 0, "index": 0, "change": { "do": "remove" } }),
    );
    let content = ask(&mut desk, json!({ "ask": "content", "page": 0 }));
    assert_eq!(content["blocks"].as_array().unwrap().len(), 0);
    assert_eq!(content["pictures"].as_array().unwrap().len(), 0);
}

#[test]
fn a_picture_is_turned_by_a_quarter() {
    let mut desk = desk(crate::redaction::picture());
    let size = |desk: &mut Desk| {
        let content = ask(desk, json!({ "ask": "content", "page": 0 }));
        let area = content["pictures"][0]["box"].clone();
        (area[2].as_f64().unwrap(), area[3].as_f64().unwrap())
    };
    let turn = json!({ "on": "content", "do": "picture", "page": 0, "index": 0, "change": { "do": "turn", "by": 90 } });
    act(
        &mut desk,
        json!({ "on": "content", "do": "picture", "page": 0, "index": 0, "change": { "do": "place", "area": [100, 100, 200, 50] } }),
    );
    let before = size(&mut desk);
    act(&mut desk, turn);
    let after = size(&mut desk);

    assert_eq!((before.0.round(), before.1.round()), (200.0, 50.0));
    assert_eq!((after.0.round(), after.1.round()), (50.0, 200.0));
}

#[test]
fn pages_get_running_numbers_with_zeros() {
    let mut desk = desk(pages(&["first", "second"]));
    let texts = ["", "", "", "", "", "<<Bates Number#6#1##>>"];
    act(
        &mut desk,
        json!({ "on": "mark", "do": "header", "pages": [0, 1], "texts": texts, "size": 9, "color": "#1d2433", "first": 1 }),
    );
    let mut again = again(&desk);

    assert_eq!(found(&mut again, 0, "000001").len(), 1);
    assert_eq!(found(&mut again, 1, "000002").len(), 1);
}

#[test]
fn a_header_keeps_its_margins_and_a_watermark_its_place() {
    let left_and_top = |order: serde_json::Value, words: &str| {
        let mut desk = desk(pages(&["first"]));
        act(&mut desk, order);
        let place = found(&mut again(&desk), 0, words)[0].clone();
        (place[0].as_f64().unwrap(), place[1].as_f64().unwrap())
    };
    let header = |margins: [f64; 4]| {
        let texts = ["Lindholm", "", "", "", "", ""];
        let order = json!({ "on": "mark", "do": "header", "pages": [0], "texts": texts, "size": 9, "color": "#1d2433", "first": 1, "face": "serif", "margins": margins });
        left_and_top(order, "Lindholm")
    };
    let mark = |offset: [f64; 2]| {
        let order = json!({ "on": "mark", "do": "watermark", "pages": [0], "text": "DRAFT", "size": 40, "color": "#d92d20", "opacity": 0.3, "turned": 0, "offset": offset });
        left_and_top(order, "DRAFT")
    };
    let (near, far) = (
        header([36.0, 36.0, 72.0, 72.0]),
        header([56.0, 36.0, 102.0, 72.0]),
    );
    let (middle, moved) = (mark([0.0, 0.0]), mark([30.0, 50.0]));

    assert!((far.0 - near.0 - 30.0).abs() < 1.0, "{near:?} {far:?}");
    assert!((far.1 - near.1 - 20.0).abs() < 1.0, "{near:?} {far:?}");
    assert!(
        (moved.0 - middle.0 - 30.0).abs() < 1.0,
        "{middle:?} {moved:?}"
    );
    assert!(
        (middle.1 - moved.1 - 50.0).abs() < 1.0,
        "{middle:?} {moved:?}"
    );
}
