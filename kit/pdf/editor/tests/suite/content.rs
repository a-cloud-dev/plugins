use crate::made::{act, again, ask, desk, found, pages};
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
