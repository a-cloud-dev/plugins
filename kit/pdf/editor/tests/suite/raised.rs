use crate::made::{act, again, ask, desk};
use pdf_editor::Desk;
use serde_json::{Value, json};

const BROWSER: &[u8] = include_bytes!("../../../docs/examples/report-browser.pdf");
const OFFICE: &[u8] = include_bytes!("../../../docs/examples/report-office.pdf");
const LAST: &str = "die Seite des Vereins und § 4 Abs. 2 der Satzung1, H2O und E = mc2.";

const WORDS: [&str; 12] = [
    "Siehe jetzt",
    "Siehe",
    "Bitte lesen:",
    "Bitte Siehe",
    "Jetzt Bitte Siehe",
    "Wer mag, liest",
    "Ganz unten steht",
    "Oben",
    "Hier ist",
    "Mehr sagt",
    "Danach kommt noch",
    "Wie immer hilft",
];

fn last(desk: &mut Desk) -> (u64, Value) {
    let content = ask(desk, json!({ "ask": "content", "page": 0 }));
    let blocks = content["blocks"].as_array().unwrap().clone();
    let held = |block: &Value| block["text"].as_str().unwrap().ends_with(LAST);
    let block = blocks.iter().find(|block| held(block)).unwrap();
    (block["block"].as_u64().unwrap(), block.clone())
}

fn write(desk: &mut Desk, text: &str) {
    let (block, _) = last(desk);
    act(
        desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": block, "text": text }),
    );
}

fn height(desk: &mut Desk) -> f64 {
    last(desk).1["box"][3].as_f64().unwrap()
}

#[test]
fn raised_and_lowered_signs_stay_where_they_are_when_the_line_is_changed() {
    for file in [BROWSER, OFFICE] {
        let mut desk = desk(file.to_vec());
        let before = height(&mut desk);
        for word in WORDS {
            write(&mut desk, &format!("{word} {LAST}"));
            assert!((height(&mut desk) - before).abs() < 0.1, "{word}");
        }

        assert!((height(&mut again(&desk)) - before).abs() < 0.1);
    }
}

#[test]
fn one_step_back_undoes_a_change_with_raised_signs() {
    let mut desk = desk(BROWSER.to_vec());
    let before = last(&mut desk);

    write(&mut desk, &format!("Bitte lesen: {LAST}"));
    desk.undo().unwrap();

    assert_eq!(last(&mut desk), before);
}

#[test]
fn a_change_with_raised_signs_adds_little_to_the_file() {
    let mut desk = desk(BROWSER.to_vec());

    write(&mut desk, &format!("Bitte lesen: {LAST}"));

    assert!(desk.save().unwrap().len() < BROWSER.len() * 5 / 4);
}
