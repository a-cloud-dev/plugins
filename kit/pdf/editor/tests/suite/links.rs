use crate::made::{act, ask, desk};
use pdf_editor::Desk;
use serde_json::{Value, json};

const BROWSER: &[u8] = include_bytes!("../../../docs/examples/report-browser.pdf");
const OFFICE: &[u8] = include_bytes!("../../../docs/examples/report-office.pdf");
const LAST: &str = "die Seite des Vereins und § 4 Abs. 2 der Satzung1, H2O und E = mc2.";

fn write(desk: &mut Desk, ends: &str, text: &str) {
    let content = ask(desk, json!({ "ask": "content", "page": 0 }));
    let blocks = content["blocks"].as_array().unwrap();
    let held = |block: &Value| block["text"].as_str().unwrap().ends_with(ends);
    let block = blocks.iter().find(|block| held(block)).unwrap()["block"].clone();
    act(
        desk,
        json!({ "on": "content", "do": "text", "page": 0, "block": block, "text": text }),
    );
}

fn places(desk: &Desk) -> Vec<Vec<f64>> {
    let links = desk.view().unwrap()["links"].clone();
    let boxes = links.as_array().unwrap().iter();
    let boxes = boxes.flat_map(|link| link["boxes"].as_array().unwrap().clone());
    boxes
        .map(|place| {
            let place = place.as_array().unwrap();
            place.iter().map(|side| side.as_f64().unwrap()).collect()
        })
        .collect()
}

#[test]
fn a_link_goes_along_with_its_words() {
    for file in [BROWSER, OFFICE] {
        let mut desk = desk(file.to_vec());
        let before = places(&desk);

        write(
            &mut desk,
            LAST,
            &format!("Bitte lesen Sie auch noch {LAST}"),
        );

        let after = places(&desk);
        assert_eq!(after.len(), 1);
        assert!(after[0][0] > before[0][0] + 50.0, "{before:?} {after:?}");
        assert!((after[0][2] - before[0][2]).abs() < 3.0);
        desk.undo().unwrap();
        assert_eq!(places(&desk), before);
    }
}

#[test]
fn a_link_goes_with_the_words_that_are_deleted() {
    let mut desk = desk(BROWSER.to_vec());

    write(&mut desk, LAST, "Siehe § 4.");

    assert!(places(&desk).is_empty());
}

fn lines(desk: &Desk) -> Vec<[f64; 2]> {
    let file = pdfcraft_cos::Document::open(std::sync::Arc::new(desk.save().unwrap())).unwrap();
    let page = pdfcraft_model::pages(&file).remove(0);
    let held = page.dict.get(b"Contents").unwrap();
    let parts = pdfcraft_cos::DecodeBudget::page().decode_contents(&file, held);
    let parts: Vec<Vec<u8>> = parts.into_iter().map(Result::unwrap).collect();
    let ops = pdfcraft_content::Pieces::join(&parts).parse().ops;
    let blue = |op: &pdfcraft_content::Op| {
        (op.is("RG") || op.is("rg")) && op.num(0) == Some(0.0) && op.num(2).unwrap() > 0.4
    };
    let mut out = Vec::new();
    let mut is_blue = false;
    for pair in ops.windows(2) {
        if pair[0].is("RG") || pair[0].is("rg") {
            is_blue = blue(&pair[0]);
        }
        if is_blue && pair[0].is("m") && pair[1].is("l") {
            out.push([pair[0].num(0).unwrap(), pair[1].num(0).unwrap()]);
        }
        if is_blue && pair[0].is("re") {
            out.push([pair[0].num(0).unwrap(), pair[0].num(2).unwrap()]);
        }
    }
    out
}

#[test]
fn the_line_under_a_link_is_drawn_once_however_often_it_is_changed() {
    for file in [BROWSER, OFFICE] {
        let mut desk = desk(file.to_vec());
        for word in ["Bitte", "Jetzt gleich", "Siehe"] {
            write(&mut desk, LAST, &format!("{word} {LAST}"));
            let drawn: f64 = lines(&desk).iter().map(|[from, to]| to - from).sum();
            assert!((95.0..190.0).contains(&drawn), "{word}: {:?}", lines(&desk));
        }
        std::fs::write(
            format!(
                "/tmp/claude-0/s/438574984345/scratchpad/out/link-{}.pdf",
                file.len()
            ),
            desk.save().unwrap(),
        )
        .unwrap();
    }
}
