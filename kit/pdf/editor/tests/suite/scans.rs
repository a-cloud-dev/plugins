use crate::made::{act, again, ask, desk, found, pages, stream, written};
use pdf_editor::Desk;
use serde_json::{Value, json};

const SCAN: &[u8] = include_bytes!("../../../docs/examples/scan.pdf");
const OFFICE: &[u8] = include_bytes!("../../../docs/examples/report-office.pdf");

fn laid(words: Value) -> Value {
    json!({ "on": "scan", "do": "lay", "pages": [{ "page": 0, "words": words }] })
}

fn over(found: &Value, [left, top, width, height]: [f64; 4]) {
    let side = |at: usize| found[at].as_f64().unwrap();
    let across = (side(0) - left).abs() < 1.0 && (side(2) - width).abs() < 1.0;
    let down = side(1) <= top && side(1) + side(3) >= top + height && side(3) < height * 1.5;
    assert!(across && down, "{found} is not over the word");
}

#[test]
fn a_page_that_is_only_a_picture_is_a_scan() {
    let scans = ask(&mut desk(SCAN.to_vec()), json!({ "ask": "scans" }));

    assert_eq!(scans, json!([{ "page": 0, "read": false }]));
}

#[test]
fn pages_with_text_and_empty_pages_are_no_scans() {
    for file in [OFFICE.to_vec(), pages(&["", "Written"])] {
        assert_eq!(ask(&mut desk(file), json!({ "ask": "scans" })), json!([]));
    }
}

#[test]
fn read_words_are_found_where_they_stand_and_stay_in_the_file() {
    let mut desk = desk(SCAN.to_vec());

    act(
        &mut desk,
        laid(json!([
            { "text": "Bootshaus", "box": [220, 44, 100, 15], "sure": 96 },
            { "text": "Gerüst", "box": [260, 400, 40, 10], "sure": 91 },
            { "text": " ", "box": [300, 400, 4, 10], "sure": 20 },
        ])),
    );

    let mut later = again(&desk);
    over(
        &found(&mut later, 0, "Bootshaus")[0],
        [220.0, 44.0, 100.0, 15.0],
    );
    assert_eq!(found(&mut later, 0, "Gerüst").len(), 1);
    let scans = ask(&mut later, json!({ "ask": "scans" }));
    assert_eq!(scans, json!([{ "page": 0, "read": true }]));
}

#[test]
fn a_page_that_lies_on_its_side_gets_its_words_in_the_right_place() {
    let mut desk = desk(SCAN.to_vec());
    act(
        &mut desk,
        json!({ "on": "sheet", "do": "turn", "pages": [0], "by": 90 }),
    );

    act(
        &mut desk,
        laid(json!([{ "text": "Bootshaus", "box": [300, 200, 120, 14], "sure": 96 }])),
    );

    over(
        &found(&mut desk, 0, "Bootshaus")[0],
        [300.0, 200.0, 120.0, 14.0],
    );
}

#[test]
fn a_page_is_not_read_twice() {
    let mut desk = desk(SCAN.to_vec());
    for word in ["Bootshaus", "Bootshans"] {
        act(
            &mut desk,
            laid(json!([{ "text": word, "box": [220, 44, 100, 15], "sure": 96 }])),
        );
    }

    assert!(found(&mut desk, 0, "Bootshans").is_empty());
    assert_eq!(found(&mut desk, 0, "Bootshaus").len(), 1);
}

#[test]
fn one_step_back_takes_the_words_away_again() {
    let mut desk = desk(SCAN.to_vec());
    act(
        &mut desk,
        laid(json!([{ "text": "Bootshaus", "box": [220, 44, 100, 15], "sure": 96 }])),
    );

    desk.undo().unwrap();

    assert!(found(&mut desk, 0, "Bootshaus").is_empty());
}

#[test]
fn a_page_read_on_its_side_is_put_upright_with_its_words() {
    for turn in [90, 180, 270] {
        let mut desk = desk(SCAN.to_vec());
        act(
            &mut desk,
            json!({ "on": "sheet", "do": "turn", "pages": [0], "by": -turn }),
        );

        let words = json!([{ "text": "Bootshaus", "box": [220, 44, 100, 15], "sure": 96 }]);
        let order = json!({ "on": "scan", "do": "lay", "pages": [{ "page": 0, "turn": turn, "words": words }] });
        let view = act(&mut desk, order)["view"].clone();

        assert!(view["pages"][0]["width"].as_f64() < view["pages"][0]["height"].as_f64());
        over(
            &found(&mut desk, 0, "Bootshaus")[0],
            [220.0, 44.0, 100.0, 15.0],
        );
    }
}

#[test]
fn words_of_a_leaning_page_lie_along_their_line() {
    let mut desk = desk(SCAN.to_vec());
    let sheet = desk.view().unwrap()["pages"][0].clone();
    let middle = sheet["height"].as_f64().unwrap() / 2.0;
    let word =
        |text: &str, left: f64| json!({ "text": text, "box": [left, middle, 40, 10], "sure": 95 });
    let words = json!([word("left", 40.0), word("right", 500.0)]);

    act(
        &mut desk,
        json!({ "on": "scan", "do": "lay", "pages": [{ "page": 0, "lean": 2.0, "words": words }] }),
    );

    let mut later = again(&desk);
    let mut top = |text: &str| found(&mut later, 0, text)[0][1].as_f64().unwrap();
    let falls = top("right") - top("left");
    let wanted = 460.0 * 2.0_f64.to_radians().sin();
    assert!((falls - wanted).abs() < 2.0, "{falls} is not {wanted}");
}

fn leaning(by: f64) -> Desk {
    let mut desk = desk(SCAN.to_vec());
    let order = json!({ "on": "scan", "do": "straighten", "pages": [{ "page": 0, "lean": -by }] });
    act(&mut desk, order);
    again(&desk)
}

fn dark(desk: &mut Desk) -> Vec<bool> {
    let asked = json!({ "page": 0, "scale": 1.0 }).to_string();
    let drawn = desk.picture(&asked).unwrap();
    drawn[8..].chunks(4).map(|dot| dot[1] < 128).collect()
}

fn unlike(a: &[bool], b: &[bool]) -> f64 {
    let ink = a.iter().filter(|dot| **dot).count() as f64;
    a.iter().zip(b).filter(|(a, b)| a != b).count() as f64 / ink
}

#[test]
fn a_leaning_page_is_put_straight_and_one_step_back_undoes_it() {
    let straight = dark(&mut desk(SCAN.to_vec()));
    let mut desk = leaning(3.0);
    let leant = dark(&mut desk);

    act(
        &mut desk,
        json!({ "on": "scan", "do": "straighten", "pages": [{ "page": 0, "lean": 3.0 }] }),
    );
    let mended = unlike(&straight, &dark(&mut again(&desk)));
    desk.undo().unwrap();

    assert!(mended * 3.0 < unlike(&straight, &leant), "{mended}");
    assert_eq!(dark(&mut desk), leant);
}

#[test]
fn words_read_on_a_leaning_page_are_put_straight_with_it() {
    let mut desk = leaning(3.0);
    let words = json!([{ "text": "Bootshaus", "box": [220, 44, 100, 15], "sure": 96 }]);
    act(
        &mut desk,
        json!({ "on": "scan", "do": "lay", "pages": [{ "page": 0, "lean": 3.0, "words": words }] }),
    );

    act(
        &mut desk,
        json!({ "on": "scan", "do": "straighten", "pages": [{ "page": 0, "lean": 3.0 }] }),
    );

    over(
        &found(&mut again(&desk), 0, "Bootshaus")[0],
        [220.0, 44.0, 100.0, 15.0],
    );
}

fn paper(desk: &mut Desk) -> u8 {
    let asked = json!({ "page": 0, "scale": 0.5 }).to_string();
    let drawn = desk.picture(&asked).unwrap();
    let mut light: Vec<u8> = drawn[8..].chunks(4).map(|dot| dot[1]).collect();
    light.sort_unstable();
    light[light.len() / 2]
}

#[test]
fn a_grey_scan_gets_white_paper_and_keeps_its_words() {
    let mut desk = leaning(1.0);
    act(
        &mut desk,
        laid(json!([{ "text": "Bootshaus", "box": [220, 44, 100, 15], "sure": 96 }])),
    );
    let before = paper(&mut desk);

    let done = act(
        &mut desk,
        json!({ "on": "scan", "do": "clean", "pages": [0] }),
    );

    let mut later = again(&desk);
    assert_eq!(done["cleaned"], json!([0]));
    assert!(paper(&mut later) >= before);
    assert_eq!(found(&mut later, 0, "Bootshaus").len(), 1);
    desk.undo().unwrap();
    assert_eq!(paper(&mut desk), before);
}

fn grey_paper() -> Desk {
    let row = |at: usize| match at % 20 {
        0..2 => format!("{}{}{}", "A0".repeat(20), "30".repeat(160), "A0".repeat(20)),
        _ => "A0".repeat(200),
    };
    let dots: String = (0..280).map(row).collect();
    desk(written(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".into(),
        "<< /Title (Invented scan) >>".into(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 280] /Contents 5 0 R /Resources << /XObject << /Im1 6 0 R >> >> >>".into(),
        stream("200 0 0 280 0 0 cm /Im1 Do"),
        format!(
            "<< /Type /XObject /Subtype /Image /Width 200 /Height 280 /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /ASCIIHexDecode /Length {} >>\nstream\n{dots}>\nendstream",
            dots.len() + 1
        ),
    ]))
}

#[test]
fn grey_paper_gets_lighter_with_the_strength_asked_for() {
    let cleaned = |level: Option<u32>| {
        let mut desk = grey_paper();
        let done = act(
            &mut desk,
            json!({ "on": "scan", "do": "clean", "pages": [0], "level": level }),
        );
        assert_eq!(done["cleaned"], json!([0]));
        paper(&mut desk)
    };
    let before = paper(&mut grey_paper());
    let (gentle, usual, strong) = (cleaned(Some(20)), cleaned(None), cleaned(Some(80)));

    assert!(before < gentle && gentle < usual, "{before} {gentle}");
    assert!(usual <= strong, "{usual} {strong}");
}

#[test]
fn comments_turn_with_the_page_they_are_on() {
    let mut desk = leaning(3.0);
    let straight =
        json!({ "on": "scan", "do": "straighten", "pages": [{ "page": 0, "lean": 3.0 }] });
    for order in [
        json!({ "on": "comment", "do": "note", "page": 0, "at": [500, 100], "text": "Here" }),
        json!({ "on": "comment", "do": "mark", "kind": "highlight", "parts": [{ "page": 0, "boxes": [[80, 700, 200, 14]] }] }),
        json!({ "on": "comment", "do": "shape", "page": 0, "figure": "line", "points": [[60, 100], [500, 100]] }),
    ] {
        act(&mut desk, order);
    }
    let centre = |held: &Value| {
        let at = |place: usize| held[place].as_f64().unwrap();
        [at(0) + at(2) / 2.0, at(1) + at(3) / 2.0]
    };
    let was = desk.view().unwrap()["comments"].clone();
    act(&mut desk, straight);
    let now = again(&desk).view().unwrap()["comments"].clone();

    let sheet = desk.view().unwrap()["pages"][0].clone();
    let middle = [
        sheet["width"].as_f64().unwrap() / 2.0,
        sheet["height"].as_f64().unwrap() / 2.0,
    ];
    let (sine, cosine) = (-3.0_f64).to_radians().sin_cos();
    for at in 0..3 {
        let [x, y] = centre(&was[at]["box"]);
        let [x, y] = [x - middle[0], y - middle[1]];
        let [seen_x, seen_y] = centre(&now[at]["box"]);
        let wanted = [
            x * cosine - y * sine + middle[0],
            x * sine + y * cosine + middle[1],
        ];
        assert!(
            (seen_x - wanted[0]).abs() < 1.5 && (seen_y - wanted[1]).abs() < 1.5,
            "{at}: {seen_x} {seen_y} {wanted:?}"
        );
    }
    desk.undo().unwrap();
    assert_eq!(desk.view().unwrap()["comments"], was);
}
