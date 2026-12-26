use crate::made::{act, again, ask, desk, one_page, stream};
use pdf_editor::Desk;
use serde_json::{Value, json};

const ROWS: [&str; 10] = [
    "The roof has let in water since the storm in October, and two of the six",
    "gates no longer close. If we wait another winter, the floor beams have",
    "to be replaced as well. Work done before June keeps the summer free",
    "for rowing. The boathouse is used most between May and September.",
    "The number of outings shows how short the time without boats has to",
    "be. The reserve covers most of it, and the town gives up to a third of",
    "the rest if we apply before the end of April. What is left is shared by the",
    "members over two years, and everyone helps on the two Saturdays in",
    "May when the boats are moved to the shed behind the harbour",
    "master.",
];

fn rows(texts: &[&str], pitch: usize) -> String {
    let lines: String = texts
        .iter()
        .enumerate()
        .map(|(at, text)| format!("BT /F1 11 Tf 72 {} Td ({text}) Tj ET\n", 700 - at * pitch))
        .collect();
    stream(&lines)
}

fn blocks(desk: &mut Desk) -> Vec<Value> {
    let content = ask(desk, json!({ "ask": "content", "page": 0 }));
    content["blocks"].as_array().unwrap().clone()
}

fn write(desk: &mut Desk, text: &str) {
    act(
        desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": 0, "text": text }),
    );
}

#[test]
fn a_paragraph_is_one_text_and_flows_on_when_words_are_added() {
    let mut desk = desk(one_page(rows(&ROWS, 16)));
    let before = blocks(&mut desk);
    let whole = ROWS.join(" ");
    let longer = format!("Three more words. {whole}");
    write(&mut desk, &longer);
    let mut again = again(&desk);
    let after = blocks(&mut again);

    assert_eq!(before.len(), 1);
    assert_eq!(before[0]["text"], whole);
    assert_eq!(after.len(), 1, "{after:#?}");
    assert_eq!(after[0]["text"], longer);
    let lines: Vec<&str> = after[0]["lines"].as_str().unwrap().split('\n').collect();
    assert!((10..=11).contains(&lines.len()), "{lines:#?}");
    assert!(
        lines[..lines.len() - 1].iter().all(|line| line.len() > 55),
        "{lines:#?}"
    );
    let wide = |block: &Value| block["box"][2].as_f64().unwrap();
    assert!((wide(&before[0]) - wide(&after[0])).abs() < 40.0);
    assert_eq!(before[0]["box"][1], after[0]["box"][1]);
}

#[test]
fn a_break_that_was_meant_stays() {
    let texts = [
        "Boathouse Lindholm",
        "Harbour street 4",
        "A longer line that shows how wide this text could be",
        "- first point of a list",
        "- second point",
    ];
    let mut desk = desk(one_page(rows(&texts, 14)));
    let whole = |desk: &mut Desk| {
        let found = blocks(desk);
        let texts: Vec<&str> = found
            .iter()
            .map(|block| block["text"].as_str().unwrap())
            .collect();
        texts.join("\n")
    };
    assert_eq!(whole(&mut desk), texts.join("\n"));

    let first = blocks(&mut desk)[0]["text"].as_str().unwrap().to_owned();
    write(&mut desk, &first.replace("street 4", "street 5"));

    assert_eq!(
        whole(&mut again(&desk)),
        texts.join("\n").replace("street 4", "street 5")
    );
}

#[test]
fn a_paragraph_keeps_its_width_however_often_it_is_changed() {
    let mut desk = desk(one_page(rows(&ROWS, 16)));
    let whole = ROWS.join(" ");
    let wide = |desk: &mut Desk| blocks(desk)[0]["box"][2].as_f64().unwrap();
    let before = wide(&mut desk);

    for extra in ["A ", "Abc abc ", "Boats ", "Gates and beams "] {
        write(&mut desk, &format!("{extra}{whole}"));
    }
    write(&mut desk, &whole);

    assert_eq!(blocks(&mut desk)[0]["lines"], ROWS.join("\n"));
    assert!((wide(&mut desk) - before).abs() < 0.5);
}

#[test]
fn a_justified_paragraph_stays_justified() {
    let mut desk = desk(one_page(rows(&ROWS, 16)));
    let whole = ROWS.join(" ");
    act(
        &mut desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": 0, "text": whole, "letters": { "align": "justify" } }),
    );
    let mut desk = again(&desk);
    let before = blocks(&mut desk)[0]["box"][2].as_f64().unwrap();

    write(&mut desk, &format!("Three more words. {whole}"));
    let after = blocks(&mut desk);

    assert_eq!(after.len(), 1);
    assert_eq!(after[0]["text"], format!("Three more words. {whole}"));
    assert!(
        (after[0]["box"][2].as_f64().unwrap() - before).abs() < 0.5,
        "{before} {after:#?}"
    );

    desk.undo().unwrap();
    assert_eq!(blocks(&mut desk)[0]["text"], whole);
}

#[test]
fn a_justified_paragraph_that_grows_leaves_the_next_one_alone() {
    let below = "BT /F1 11 Tf 72 532 Td (Short words at the end.) Tj ET\n";
    let lines: String = ROWS
        .iter()
        .enumerate()
        .map(|(at, text)| format!("BT /F1 11 Tf 72 {} Td ({text}) Tj ET\n", 700 - at * 16))
        .collect();
    let mut desk = desk(one_page(stream(&format!("{lines}{below}"))));
    let whole = ROWS.join(" ");
    let even = |desk: &mut Desk, text: &str| {
        act(
            desk,
            json!({ "on": "content", "do": "text", "page": 0, "block": 0, "text": text, "letters": { "align": "justify", "width": 344.0 } }),
        );
    };
    even(&mut desk, &whole);
    let longer = format!("Three more words. Three more words. Boats and gates again. {whole}");
    even(&mut desk, &longer);

    let after = blocks(&mut desk);
    let all: Vec<&str> = after
        .iter()
        .map(|block| block["text"].as_str().unwrap())
        .collect();
    assert_eq!(all.join("\n"), format!("{longer}\nShort words at the end."));
    assert!((after[0]["box"][2].as_f64().unwrap() - 344.0).abs() < 0.5);
}

#[test]
fn a_line_break_in_a_justified_paragraph_is_not_refused() {
    let mut desk = desk(one_page(rows(&ROWS, 16)));
    let whole = ROWS.join(" ");
    act(
        &mut desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": 0, "text": whole, "letters": { "align": "justify" } }),
    );
    let broken = whole.replacen("close. If", "close.\nIf", 1);

    write(&mut desk, &broken);

    let after = blocks(&mut desk);
    let all: Vec<&str> = after
        .iter()
        .map(|block| block["text"].as_str().unwrap())
        .collect();
    assert_eq!(all.join("\n"), broken);
}

#[test]
fn a_paragraph_of_mixed_letters_keeps_its_words_and_its_column() {
    let example = include_bytes!("../../../docs/examples/mixed-letters.pdf");
    let mut desk = desk(example.to_vec());
    let of = |found: &[Value], words: &str| {
        let holds = |block: &&Value| block["text"].as_str().unwrap().contains(words);
        found.iter().find(holds).unwrap().clone()
    };
    let before = of(&blocks(&mut desk), "storm in October");
    let longer = format!("Since the new year: {}", before["text"].as_str().unwrap());
    act(
        &mut desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": before["block"], "text": longer }),
    );
    let after = of(&blocks(&mut again(&desk)), "storm in October");

    let wide = |block: &Value| block["box"][2].as_f64().unwrap();
    assert_eq!(after["text"], longer);
    assert!(wide(&after) < wide(&before) + 2.0, "{after:#?}");
}

fn changed_eight_times(file: &[u8]) {
    let mut desk = desk(file.to_vec());
    let held = |desk: &mut Desk| {
        let all = blocks(desk);
        assert_eq!(all.len(), 2, "{all:#?}");
        all[0].clone()
    };
    let mut wanted = held(&mut desk)["text"].as_str().unwrap().to_owned();
    let full = held(&mut desk)["box"][2].as_f64().unwrap();
    for turn in 0..8 {
        wanted = match turn % 2 {
            0 => format!("Since the new year: {wanted}"),
            _ => wanted.replacen("beams", "beams and doors", 1),
        };
        write(&mut desk, &wanted);
        let now = held(&mut desk);
        assert_eq!(now["text"], wanted, "{turn}");
        let wide = now["box"][2].as_f64().unwrap();
        assert!((wide - full).abs() < 4.0, "{turn}: {wide} {full}");
    }
    desk.undo().unwrap();
    assert_ne!(held(&mut desk)["text"], wanted);
}

#[test]
fn a_mixed_paragraph_of_an_office_stays_one_and_even() {
    changed_eight_times(include_bytes!("../../../docs/examples/mixed-office.pdf"));
}

#[test]
fn a_mixed_paragraph_of_a_browser_stays_one_and_even() {
    changed_eight_times(include_bytes!("../../../docs/examples/mixed-browser.pdf"));
}
