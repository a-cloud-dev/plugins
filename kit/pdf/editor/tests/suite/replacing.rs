use crate::growing::write;
use crate::made::{act, again, ask, desk, found};
use pdf_editor::Desk;
use serde_json::{Value, json};

const OFFICE: &[u8] = include_bytes!("../../../docs/examples/report-office.pdf");

fn replace(desk: &mut Desk, order: Value) -> Value {
    let mut whole = json!({ "on": "content", "do": "replace" });
    for (key, value) in order.as_object().unwrap() {
        whole[key] = value.clone();
    }
    act(desk, whole)
}

fn texts(desk: &mut Desk) -> Vec<String> {
    let blocks = ask(desk, json!({ "ask": "content", "page": 0 }))["blocks"].take();
    let blocks = blocks.as_array().unwrap().iter();
    blocks
        .map(|own| own["text"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn every_place_is_replaced_in_one_step_and_the_rest_stays() {
    let mut desk = desk(OFFICE.to_vec());
    let before = texts(&mut desk);
    let order = json!({ "find": "der", "with": "jener", "whole": true, "exact": true });
    let done = replace(&mut desk, order);
    assert_eq!(done["replaced"], 10);

    let now = texts(&mut desk);
    let wanted: Vec<String> = before
        .iter()
        .map(|text| {
            let words = text
                .split(' ')
                .map(|word| if word == "der" { "jener" } else { word });
            words.collect::<Vec<_>>().join(" ")
        })
        .collect();
    assert_eq!(now, wanted);
    assert_eq!(texts(&mut again(&desk)), wanted);
    desk.undo().unwrap();
    assert_eq!(texts(&mut desk), before);
    desk.redo().unwrap();
    assert_eq!(texts(&mut desk), wanted);
}

#[test]
fn one_chosen_place_is_replaced() {
    let mut desk = desk(OFFICE.to_vec());
    let hits = found(&mut desk, 0, "Spalte");
    let spots: Vec<Value> = hits
        .iter()
        .map(|hit| {
            let side = |at: usize| hit[at].as_f64().unwrap();
            json!([side(0) + 1.0, side(1) + side(3) / 2.0])
        })
        .collect();
    assert_eq!(spots.len(), 3);
    let only = json!({ "page": 0, "spots": spots, "nth": 1 });
    let done = replace(
        &mut desk,
        json!({ "find": "Spalte", "with": "Reihe", "only": only }),
    );
    assert_eq!(done["replaced"], 1);
    let left = texts(&mut desk)
        .into_iter()
        .find(|text| text.starts_with("In der linken"))
        .unwrap();
    assert!(
        left.starts_with("In der linken Spalte") && left.contains("in der Reihe bleiben"),
        "{left}"
    );
}

#[test]
fn a_word_may_grow_out_of_itself_or_go() {
    let mut desk = desk(OFFICE.to_vec());
    let done = replace(
        &mut desk,
        json!({ "find": "Dach", "with": "Dachstuhl", "whole": true }),
    );
    assert_eq!(done["replaced"], 3);
    assert!(texts(&mut desk).contains(&"Dachstuhl".to_owned()));
    for (gone, first) in [("zwei ", "Stück"), ("Stück", "")] {
        let done = replace(&mut desk, json!({ "find": gone, "with": "" }));
        assert!(done["replaced"].as_u64() > Some(0));
        let now = texts(&mut desk);
        assert!(now.iter().all(|text| !text.contains("  ")), "{now:#?}");
        assert!(first.is_empty() || now.contains(&first.to_owned()));
    }
    let done = replace(&mut desk, json!({ "find": "sechs", "with": "" }));
    assert_eq!(done["replaced"], 1);
    assert!(
        texts(&mut desk)
            .iter()
            .any(|text| text.contains("und der Tore"))
    );
}

#[test]
fn nothing_found_changes_nothing() {
    let mut desk = desk(OFFICE.to_vec());
    let done = replace(&mut desk, json!({ "find": "Segelboot", "with": "Kahn" }));
    assert_eq!(
        (&done["replaced"], &done["changed"]),
        (&json!(0), &json!(false))
    );
    let empty = json!({ "on": "content", "do": "replace", "find": " ", "with": "x" });
    assert!(desk.act(&empty.to_string(), None).is_err());
}

fn doubled(times: usize) -> Desk {
    let mut desk = desk(OFFICE.to_vec());
    for have in 1..times {
        act(
            &mut desk,
            json!({ "on": "sheet", "do": "copy", "pages": [have - 1] }),
        );
    }
    again(&desk)
}

#[test]
fn pages_gathered_before_are_written_in_one_step() {
    let query = json!({ "find": "der", "with": "jener", "whole": true });
    let mut slow = doubled(2);
    let mut asked = query.clone();
    asked["ask"] = json!("replacing");
    for page in 0..2 {
        asked["page"] = json!(page);
        assert_eq!(ask(&mut slow, asked.clone()), json!(10));
    }
    assert!(found(&mut slow, 1, "jener").is_empty());
    let done = replace(&mut slow, query.clone());
    assert_eq!(done["replaced"], 20);
    assert_eq!(found(&mut slow, 1, "jener").len(), 10);
    slow.undo().unwrap();
    assert!(found(&mut slow, 0, "jener").is_empty() && found(&mut slow, 1, "jener").is_empty());
    assert!(slow.undo().is_err());
}

#[test]
fn what_was_gathered_is_dropped_when_the_file_has_changed() {
    let mut desk = desk(OFFICE.to_vec());
    let query = json!({ "find": "Tore", "with": "Türen", "whole": true });
    let mut asked = query.clone();
    asked["ask"] = json!("replacing");
    asked["page"] = json!(0);
    assert_eq!(ask(&mut desk, asked), json!(3));
    write(&mut desk, "Tore", "Fenster");
    assert_eq!(replace(&mut desk, query)["replaced"], 2);
    assert!(texts(&mut desk).contains(&"Fenster".to_owned()));
}
#[test]
fn a_word_in_a_rewritten_line_is_found_marked_and_chosen_alone() {
    let mut desk = desk(OFFICE.to_vec());
    write(&mut desk, "Tore", "Tor");
    replace(
        &mut desk,
        json!({ "find": "Dach", "with": "Giebel", "exact": true }),
    );
    for word in ["Giebel", "Sturm", "Rinnen"] {
        let hits = found(&mut desk, 0, word);
        assert!(!hits.is_empty(), "{word}");
        for hit in &hits {
            assert!(hit[2].as_f64().unwrap() < 60.0, "{word}: {hit}");
        }
        let side = |at: usize| hits[0][at].as_f64().unwrap();
        let spot = json!({ "page": 0, "x": side(0) + 3.0, "y": side(1) + side(3) / 2.0 });
        let asked = json!({ "ask": "select", "from": spot, "to": spot, "unit": "word" });
        assert_eq!(ask(&mut desk, asked)["text"], word);
    }
    let whole = ask(
        &mut desk,
        json!({ "ask": "find", "page": 0, "words": "• Giebel decken" }),
    );
    assert_eq!(whole.as_array().unwrap().len(), 1);
}
