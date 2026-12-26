use crate::made::{act, again, ask, desk, pages};
use pdf_editor::{Desk, Joined};
use serde_json::{Value, json};

fn texts(desk: &mut Desk) -> Vec<String> {
    let count = desk.view().unwrap()["pages"].as_array().unwrap().len();
    (0..count)
        .map(|page| {
            ask(desk, json!({ "ask": "read", "page": page }))
                .as_str()
                .unwrap()
                .trim()
                .to_string()
        })
        .collect()
}

fn three() -> Desk {
    desk(pages(&["one", "two", "three"]))
}

fn sheet(order: &mut Value) -> Value {
    order["on"] = json!("sheet");
    order.take()
}

#[test]
fn pages_are_moved_turned_copied_and_removed() {
    let mut desk = three();
    act(
        &mut desk,
        sheet(&mut json!({ "do": "move", "pages": [2], "to": 0 })),
    );
    assert_eq!(texts(&mut desk), ["three", "one", "two"]);
    act(
        &mut desk,
        sheet(&mut json!({ "do": "remove", "pages": [1] })),
    );
    assert_eq!(texts(&mut desk), ["three", "two"]);
    act(&mut desk, sheet(&mut json!({ "do": "copy", "pages": [0] })));
    act(
        &mut desk,
        sheet(&mut json!({ "do": "blank", "at": 0, "width": 300, "height": 400 })),
    );
    let answer = act(
        &mut desk,
        sheet(&mut json!({ "do": "turn", "pages": [1], "by": 90 })),
    );
    assert_eq!(answer["view"]["pages"][1]["width"], 842.0);
    assert_eq!(texts(&mut again(&desk)), ["", "three", "three", "two"]);
    for _ in 0..5 {
        desk.undo().unwrap();
    }
    assert_eq!(texts(&mut desk), ["one", "two", "three"]);
}

#[test]
fn a_file_is_inserted_split_and_joined() {
    let mut desk = three();
    let order = json!({ "on": "sheet", "do": "insert", "at": 1, "name": "other.pdf" }).to_string();
    desk.act(&order, Some(pages(&["guest"]))).unwrap();
    assert_eq!(texts(&mut desk), ["one", "guest", "two", "three"]);
    let parts = desk.split(r#"{"every":3}"#).unwrap();
    assert_eq!(parts.len(), 2);
    let mut last = crate::made::desk(parts[1].2.clone());
    assert_eq!(texts(&mut last), ["three"]);
    let out = desk.export(r#"{"as":"pages","pages":[1,2]}"#).unwrap();
    assert_eq!(texts(&mut crate::made::desk(out)), ["guest", "two"]);
    let mut joined = Joined::new();
    assert_eq!(joined.add("a.pdf", pages(&["a"]), None).unwrap(), 1);
    assert_eq!(
        joined.add("b.txt", b"plain words".to_vec(), None).unwrap(),
        1
    );
    let whole = texts(&mut crate::made::desk(joined.join().unwrap()));
    assert_eq!(whole, ["a", "plain words"]);
}

#[test]
fn pages_take_the_place_of_others_and_comments_stay() {
    let mut desk = three();
    act(
        &mut desk,
        json!({ "on": "comment", "do": "note", "page": 1, "at": [100, 100], "text": "Keep me" }),
    );
    let swap = |from: usize| {
        json!({ "on": "sheet", "do": "swap", "pages": [0, 1], "name": "new.pdf", "from": from })
            .to_string()
    };
    let other = pages(&["alpha", "beta", "gamma"]);
    let answer = desk.act(&swap(1), Some(other.clone())).unwrap();

    assert_eq!(answer["view"]["comments"][0]["text"], "Keep me");
    assert_eq!(texts(&mut again(&desk)), ["beta", "gamma", "three"]);
    assert_eq!(desk.act(&swap(2), Some(other)).unwrap_err(), "too_short: 3");
}
