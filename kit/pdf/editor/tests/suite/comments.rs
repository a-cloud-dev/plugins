use crate::made::{act, again, ask, desk, found, has, pages};
use serde_json::json;

#[test]
fn a_highlight_is_saved_and_comes_back() {
    let start = pages(&["The rent is due on the first day", "Second page"]);
    let mut desk = desk(start.clone());
    let boxes = found(&mut desk, 0, "rent is due");
    assert_eq!(boxes.len(), 1);
    let answer = act(
        &mut desk,
        json!({ "on": "comment", "do": "mark", "kind": "highlight", "parts": [{ "page": 0, "boxes": boxes }] }),
    );
    assert_eq!(answer["redraw"], json!([0]));
    assert_eq!(answer["view"]["state"]["changed"], true);
    let saved = desk.save().unwrap();
    assert!(
        saved.starts_with(&start),
        "the first version stays untouched in the file"
    );
    assert!(has(&saved, "StrangeThing"));
    let view = again(&desk).view().unwrap();
    let comments = view["comments"].as_array().unwrap();
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0]["kind"], "Highlight");
    assert_eq!(comments[0]["author"], "Ada Example");
    let (new, old) = (&comments[0]["quads"][0], &boxes[0]);
    for side in 0..4 {
        assert!((new[side].as_f64().unwrap() - old[side].as_f64().unwrap()).abs() < 0.5);
    }
}

#[test]
fn a_note_is_answered_accepted_and_removed() {
    let mut desk = desk(pages(&["One page"]));
    act(
        &mut desk,
        json!({ "on": "comment", "do": "note", "page": 0, "at": [100, 100], "text": "Please check" }),
    );
    act(
        &mut desk,
        json!({ "on": "comment", "do": "answer", "page": 0, "index": 0, "text": "Checked" }),
    );
    let answer = act(
        &mut desk,
        json!({ "on": "comment", "do": "state", "page": 0, "index": 0, "state": "accepted" }),
    );
    let comments = answer["view"]["comments"].as_array().unwrap().clone();
    assert!(comments.iter().any(
        |note| note["text"] == "Checked" && note["answers"] == json!({ "page": 0, "index": 0 })
    ));
    assert!(comments.iter().any(|note| note["state"] == "Accepted"));
    let answer = act(
        &mut desk,
        json!({ "on": "comment", "do": "remove", "page": 0, "index": 0 }),
    );
    assert_eq!(answer["view"]["comments"], json!([]));
    let undone = desk.undo().unwrap();
    assert!(undone["view"]["comments"].as_array().unwrap().len() >= 3);
}

#[test]
fn every_kind_of_drawing_is_written() {
    let mut desk = desk(pages(&["One page"]));
    let orders = [
        json!({ "on": "comment", "do": "text", "page": 0, "area": [60, 200, 200, 40], "text": "Typed", "size": 12 }),
        json!({ "on": "comment", "do": "draw", "page": 0, "strokes": [[[10, 10], [40, 50], [90, 20]]] }),
        json!({ "on": "comment", "do": "shape", "page": 0, "figure": "rectangle", "points": [[50, 50], [120, 90]] }),
        json!({ "on": "comment", "do": "shape", "page": 0, "figure": "arrow", "points": [[50, 150], [120, 190]] }),
        json!({ "on": "comment", "do": "shape", "page": 0, "figure": "cloud", "points": [[50, 250], [120, 250], [90, 320]] }),
        json!({ "on": "comment", "do": "stamp", "page": 0, "area": [200, 300, 140, 40], "stamp": "Approved" }),
    ];
    for order in orders {
        act(&mut desk, order);
    }
    let view = again(&desk).view().unwrap();
    let mut kinds: Vec<_> = view["comments"]
        .as_array()
        .unwrap()
        .iter()
        .map(|note| note["kind"].as_str().unwrap())
        .collect();
    kinds.sort_unstable();
    assert_eq!(
        kinds,
        ["FreeText", "Ink", "Line", "Polygon", "Square", "Stamp"]
    );
}

#[test]
fn text_is_selected_across_pages() {
    let mut desk = desk(pages(&["First words here", "Second words here"]));
    let asked = json!({ "ask": "select", "unit": "letter", "from": { "page": 0, "x": 100, "y": 78 }, "to": { "page": 1, "x": 118, "y": 78 } });
    let chosen = ask(&mut desk, asked);
    assert_eq!(chosen["parts"].as_array().unwrap().len(), 2);
    assert!(
        chosen["text"]
            .as_str()
            .unwrap()
            .contains("words here\nSecond")
    );
    let word = json!({ "ask": "select", "unit": "word", "from": { "page": 0, "x": 110, "y": 78 }, "to": { "page": 0, "x": 110, "y": 78 } });
    assert_eq!(ask(&mut desk, word)["text"], "words");
}
