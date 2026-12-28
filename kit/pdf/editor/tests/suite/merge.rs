use crate::made::{act, ask, desk, found, pages};
use pdf_editor::Desk;
use serde_json::{Value, json};

const OFFICE: &[u8] = include_bytes!("../../../docs/examples/report-office.pdf");

fn two(file: &[u8]) -> (Desk, Desk) {
    (desk(file.to_vec()), desk(file.to_vec()))
}

fn stored(desk: &mut Desk) -> Vec<u8> {
    let sent = desk.send(true).unwrap();
    desk.kept(sent.stamp);
    sent.bytes
}

fn comments(desk: &Desk) -> Vec<Value> {
    desk.view().unwrap()["comments"].as_array().unwrap().clone()
}

fn note(page: usize, text: &str) -> Value {
    json!({ "on": "comment", "do": "note", "page": page, "at": [80, 90], "text": text })
}

fn write(desk: &mut Desk, from: &str, to: &str) {
    let content = ask(desk, json!({ "ask": "content", "page": 0 }));
    let blocks = content["blocks"].as_array().unwrap();
    let block = blocks.iter().find(|block| block["text"] == from).unwrap()["block"].clone();
    act(
        desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": block, "text": to }),
    );
}

#[test]
fn comments_of_two_people_stand_side_by_side() {
    let (mut ada, mut ben) = two(&pages(&["One", "Two"]));
    act(&mut ada, note(0, "From Ada"));
    act(&mut ben, note(0, "From Ben"));
    act(&mut ben, note(1, "Ben again"));

    ben.merge(stored(&mut ada)).unwrap();
    ada.merge(stored(&mut ben)).unwrap();

    for held in [&ada, &ben] {
        let mut texts: Vec<_> = comments(held)
            .iter()
            .map(|one| one["text"].clone())
            .collect();
        texts.sort_by_key(ToString::to_string);
        assert_eq!(texts, ["Ben again", "From Ada", "From Ben"]);
    }
}

#[test]
fn notes_placed_first_and_written_later_by_two_people_both_stay() {
    let (mut ada, mut ben) = two(&pages(&["One"]));
    let place = |at: [u32; 2]| json!({ "on": "comment", "do": "note", "page": 0, "at": at });
    let text = |words: &str| json!({ "on": "comment", "do": "write", "page": 0, "index": 0, "text": words });
    act(&mut ada, place([80, 400]));
    act(&mut ben, place([80, 90]));
    act(&mut ben, text("From Ben"));

    ben.merge(stored(&mut ada)).unwrap();
    act(&mut ada, text("From Ada"));
    ben.merge(stored(&mut ada)).unwrap();
    ada.merge(stored(&mut ben)).unwrap();

    for held in [&ada, &ben] {
        let said: Vec<_> = comments(held)
            .iter()
            .map(|one| one["text"].clone())
            .collect();
        assert_eq!(said, ["From Ben", "From Ada"]);
    }
}

#[test]
fn two_paragraphs_changed_by_two_people_are_both_changed() {
    let (mut ada, mut ben) = two(OFFICE);
    write(&mut ada, "Dach", "Dächer");
    write(&mut ben, "zwei Stück", "drei Stück");
    write(&mut ben, "• Boden prüfen", "• Boden zweimal prüfen");

    ben.merge(stored(&mut ada)).unwrap();

    let mut held = desk(ben.send(true).unwrap().bytes);
    for words in ["Dächer", "drei Stück", "Boden zweimal prüfen"] {
        assert_eq!(found(&mut held, 0, words).len(), 1, "{words}");
    }
}

#[test]
fn an_answer_finds_its_comment_when_others_were_removed() {
    let mut first = desk(pages(&["One"]));
    act(&mut first, note(0, "Leave out"));
    act(&mut first, note(0, "Keep this"));
    let keep = comments(&first).pop().unwrap()["index"].clone();
    let (mut ada, mut ben) = two(&first.send(true).unwrap().bytes);
    act(
        &mut ada,
        json!({ "on": "comment", "do": "remove", "page": 0, "index": 0 }),
    );
    act(
        &mut ben,
        json!({ "on": "comment", "do": "answer", "page": 0, "index": keep, "text": "Yes" }),
    );

    ben.merge(stored(&mut ada)).unwrap();

    let all = comments(&ben);
    let at = |text: &str| all.iter().find(|one| one["text"] == text).unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(at("Yes")["answers"]["index"], at("Keep this")["index"]);
}

#[test]
fn a_comment_goes_with_its_page_when_pages_were_moved() {
    let (mut ada, mut ben) = two(&pages(&["One", "Two", "Three"]));
    act(
        &mut ada,
        json!({ "on": "sheet", "do": "remove", "pages": [0] }),
    );
    act(
        &mut ada,
        json!({ "on": "sheet", "do": "move", "pages": [1], "to": 0 }),
    );
    act(&mut ben, note(2, "On three"));

    ben.merge(stored(&mut ada)).unwrap();

    assert_eq!(comments(&ben)[0]["page"], 0);
    assert_eq!(found(&mut ben, 0, "Three").len(), 1);
}

#[test]
fn what_cannot_be_put_together_changes_nothing() {
    let file = pages(&["One", "Two"]);
    let remove = json!({ "on": "sheet", "do": "remove", "pages": [1] });
    let turn_round = json!({ "on": "sheet", "do": "reverse", "pages": [0, 1] });
    for (theirs, mine) in [(remove.clone(), note(1, "Gone")), (remove, turn_round)] {
        let (mut ada, mut ben) = two(&file);
        act(&mut ada, theirs);
        act(&mut ben, mine);
        let before = ben.view().unwrap();

        assert_eq!(ben.merge(stored(&mut ada)), Err("clash".into()));

        assert_eq!(ben.view().unwrap(), before);
    }
}

#[test]
fn the_same_paragraph_changed_twice_is_a_clash() {
    let (mut ada, mut ben) = two(OFFICE);
    write(&mut ada, "Dach", "Dächer");
    write(&mut ben, "Dach", "Vordach");

    assert_eq!(ben.merge(stored(&mut ada)), Err("clash".into()));
}

#[test]
fn a_file_of_another_origin_is_not_put_together() {
    let mut ben = desk(pages(&["One"]));
    act(&mut ben, note(0, "Mine"));

    assert_eq!(ben.merge(pages(&["Another"])), Err("clash".into()));
}

#[test]
fn only_what_is_not_saved_yet_is_done_again() {
    let (mut ada, mut ben) = two(&pages(&["One"]));
    act(&mut ben, note(0, "Saved"));
    let shared = stored(&mut ben);
    ada.merge(shared).unwrap();
    act(&mut ben, note(0, "Not saved"));
    act(&mut ben, note(0, "Taken back"));
    ben.undo().unwrap();
    act(&mut ada, note(0, "Ada"));

    ben.merge(stored(&mut ada)).unwrap();

    let texts: Vec<_> = comments(&ben)
        .iter()
        .map(|one| one["text"].clone())
        .collect();
    assert_eq!(texts, ["Saved", "Ada", "Not saved"]);
}

#[test]
fn taking_back_what_is_saved_already_is_a_clash() {
    let (mut ada, mut ben) = two(&pages(&["One"]));
    act(&mut ben, note(0, "Saved"));
    let shared = stored(&mut ben);
    ada.merge(shared).unwrap();
    act(&mut ada, note(0, "Ada"));
    ben.undo().unwrap();

    assert_eq!(ben.merge(stored(&mut ada)), Err("clash".into()));
}

#[test]
fn both_may_go_on_after_putting_together() {
    let (mut ada, mut ben) = two(&pages(&["One"]));
    for round in 0..4 {
        act(&mut ada, note(0, &format!("Ada {round}")));
        act(&mut ben, note(0, &format!("Ben {round}")));
        ben.merge(stored(&mut ada)).unwrap();
        ada.merge(stored(&mut ben)).unwrap();
    }

    assert_eq!(comments(&ada).len(), 8);
    assert_eq!(comments(&ben).len(), 8);
}

#[test]
fn fields_are_filled_together_but_never_over_each_other() {
    let mut first = desk(pages(&["One"]));
    for (at, name) in [(70, "Name"), (110, "City")] {
        let area = [120, at, 200, 20];
        act(
            &mut first,
            json!({ "on": "form", "do": "add", "page": 0, "area": area, "kind": { "as": "text" }, "name": name }),
        );
    }
    let file = first.send(true).unwrap().bytes;
    let write =
        |name: &str, text: &str| json!({ "on": "form", "do": "write", "name": name, "text": text });
    let (mut ada, mut ben) = two(&file);
    act(&mut ada, write("Name", "Ada"));
    act(&mut ben, write("City", "Wien"));
    act(&mut ben, write("City", "Graz"));

    let theirs = stored(&mut ada);
    ben.merge(theirs.clone()).unwrap();

    let fields = ben.view().unwrap()["fields"].clone();
    assert_eq!(
        [&fields[0]["value"], &fields[1]["value"]],
        [&json!(["Ada"]), &json!(["Graz"])]
    );
    let mut cleo = desk(file);
    act(&mut cleo, write("Name", "Cleo"));
    assert_eq!(cleo.merge(theirs), Err("clash".into()));
}

#[test]
fn a_link_is_found_again_when_another_was_removed() {
    let mut first = desk(pages(&["One"]));
    for (at, name) in [(200, "a"), (300, "b")] {
        let to = json!({ "url": format!("https://{name}.example/") });
        let area = [100, at, 60, 20];
        act(
            &mut first,
            json!({ "on": "content", "do": "addLink", "page": 0, "area": area, "to": to }),
        );
    }
    let links = first.view().unwrap()["links"].clone();
    let of = |name: &str| {
        let held = format!("https://{name}.example/");
        let mut all = links.as_array().unwrap().iter();
        all.find(|link| link["to"]["url"] == held).unwrap()["index"].clone()
    };
    let (mut ada, mut ben) = two(&first.send(true).unwrap().bytes);
    act(
        &mut ada,
        json!({ "on": "content", "do": "removeLink", "page": 0, "index": of("a") }),
    );
    let to = json!({ "url": "https://c.example/" });
    act(
        &mut ben,
        json!({ "on": "content", "do": "changeLink", "page": 0, "index": of("b"), "to": to }),
    );

    ben.merge(stored(&mut ada)).unwrap();

    let left = ben.view().unwrap()["links"].clone();
    assert_eq!(left.as_array().unwrap().len(), 1);
    assert_eq!(left[0]["to"]["url"], "https://c.example/");
}
