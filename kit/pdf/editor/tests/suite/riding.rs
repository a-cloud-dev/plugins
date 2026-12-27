use crate::growing::{side, starting, write};
use crate::made::{act, ask, desk, stream, written};
use pdf_editor::Desk;
use serde_json::{Value, json};

const BROWSER: &[u8] = include_bytes!("../../../docs/examples/report-browser.pdf");
const DOT: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 2, 0,
    0, 0, 144, 119, 83, 222, 0, 0, 0, 12, 73, 68, 65, 84, 120, 218, 99, 184, 96, 96, 0, 0, 3, 4, 1,
    49, 74, 66, 166, 219, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];
const MORE: &str = " Und noch ein Satz, der den Absatz um mindestens eine ganze Zeile länger macht, als er es vorher gewesen ist.";

fn grown(desk: &mut Desk, start: &str) -> f64 {
    let held = starting(desk, start);
    let text = held["text"].as_str().unwrap().to_owned();
    write(desk, &text, &format!("{text}{MORE}"));
    side(&starting(desk, start), 3) - side(&held, 3)
}

fn level(value: &Value) -> f64 {
    value.as_f64().unwrap()
}

fn places(desk: &mut Desk) -> [f64; 4] {
    let view = desk.view().unwrap();
    [
        level(&picture(desk, 0)[1]),
        level(&view["comments"][0]["box"][1]),
        level(&view["fields"][0]["places"][0]["box"][1]),
        level(&view["links"][1]["boxes"][0][1]),
    ]
}

fn picture(desk: &mut Desk, at: usize) -> Value {
    ask(desk, json!({ "ask": "content", "page": 0 }))["pictures"][at]["box"].clone()
}

#[test]
fn pictures_notes_fields_and_links_go_down_with_the_text() {
    let mut desk = desk(BROWSER.to_vec());
    let below = side(&starting(&mut desk, "Siehe"), 1);
    let picture_order = json!({ "on": "content", "do": "addPicture", "page": 0, "area": [400, below, 40, 12], "name": "dot.png" });
    desk.act(&picture_order.to_string(), Some(DOT.to_vec()))
        .unwrap();
    for order in [
        json!({ "on": "comment", "do": "note", "page": 0, "at": [300, below], "text": "Bitte prüfen" }),
        json!({ "on": "form", "do": "add", "page": 0, "area": [460, below, 60, 12], "kind": { "as": "text" }, "name": "Name" }),
        json!({ "on": "content", "do": "addLink", "page": 0, "area": [350, below, 40, 12], "to": { "url": "https://example.com/" } }),
    ] {
        act(&mut desk, order);
    }
    let before = places(&mut desk);

    let by = grown(&mut desk, "das Dach");

    let after = places(&mut desk);
    assert!(by > 10.0);
    for (then, now) in before.iter().zip(after) {
        assert!((now - then - by).abs() < 1.5, "{then} {now} {by}");
    }
}

const ROWS: &str = "BT /F1 14 Tf 18 TL 72 760 Td (Das Dach leckt seit dem Sturm im Herbst, und zwei Tore) Tj T* (schliessen nicht mehr.) Tj ET";
const NEXT: &str = "BT /F1 14 Tf 72 500 Td (Danach geht es weiter.) Tj ET";

fn drawn(pictures: &str) -> Desk {
    let image = "<< /Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceGray /BitsPerComponent 8 /Length 1 >>\nstream\nZ\nendstream";
    desk(written(&[
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [5 0 R] /Count 1 >>".to_owned(),
        "<< /Title (Bootshaus) >>".to_owned(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 6 0 R /Resources << /Font << /F1 4 0 R >> /XObject << /Im1 7 0 R >> >> >>".to_owned(),
        stream(&format!("{ROWS} {pictures} {NEXT}")),
        image.to_owned(),
    ]))
}

#[test]
fn turned_and_mirrored_pictures_go_straight_down() {
    let mut desk = drawn(
        "q 0 80 -60 0 200 645 cm /Im1 Do Q q 40 0 0 -40 300 725 cm /Im1 Do Q q .1 0 0 .1 0 0 cm 500 100 -100 500 4000 6250 cm /Im1 Do Q",
    );
    let before = [0, 1, 2].map(|at| picture(&mut desk, at));

    let by = grown(&mut desk, "Das Dach");

    assert!(by > 10.0);
    for (at, then) in before.iter().enumerate() {
        let now = picture(&mut desk, at);
        assert!((level(&now[1]) - level(&then[1]) - by).abs() < 1.5);
        for side in [0, 2, 3] {
            assert!((level(&now[side]) - level(&then[side])).abs() < 0.01);
        }
    }
}

#[test]
fn a_picture_beside_the_text_keeps_the_page_as_it_is() {
    let mut desk = drawn("q 60 0 0 160 480 600 cm /Im1 Do Q");
    let before = side(&starting(&mut desk, "Danach"), 1);

    grown(&mut desk, "Das Dach");

    assert!((side(&starting(&mut desk, "Danach"), 1) - before).abs() < 0.01);
}

#[test]
fn text_never_runs_over_a_field_below_it() {
    let mut desk = drawn("");
    act(
        &mut desk,
        json!({ "on": "form", "do": "add", "page": 0, "area": [72, 112, 200, 20], "kind": { "as": "text" }, "name": "Name" }),
    );
    let place = |desk: &mut Desk| {
        let view = desk.view().unwrap();
        level(&view["fields"][0]["places"][0]["box"][1])
    };
    let before = place(&mut desk);

    let by = grown(&mut desk, "Das Dach");

    let text = starting(&mut desk, "Das Dach");
    assert!(by > 10.0 && place(&mut desk) > before + 10.0);
    assert!(side(&text, 1) + side(&text, 3) <= place(&mut desk) + 1.0);
}
