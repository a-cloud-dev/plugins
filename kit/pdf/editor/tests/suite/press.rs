use crate::made::{act, ask, desk, has, stream, unpacked, written};
use pdf_editor::Desk;
use serde_json::{Value, json};

fn flyer(boxes: &str, wide: u32) -> Vec<u8> {
    let drawn = format!(
        "0.8 0.1 0.1 rg 20 20 50 50 re f q {wide} 0 0 {wide} 72 600 cm /Im1 Do Q BT /F1 20 Tf 72 500 Td (Regatta) Tj ET"
    );
    let dots = "x".repeat(300 * 300);
    written(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [5 0 R] /Count 1 >>".into(),
        "<< /Title (Invented flyer) >>".into(),
        format!(
            "<< /Type /XObject /Subtype /Image /Width 300 /Height 300 /ColorSpace /DeviceGray /BitsPerComponent 8 /Length {} >>\nstream\n{dots}\nendstream",
            dots.len()
        ),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 859] {boxes} /Contents 6 0 R /Resources << /XObject << /Im1 4 0 R >> /Font << /F1 7 0 R >> >> >>"
        ),
        stream(&drawn),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),
    ])
}

fn told(desk: &mut Desk, rule: &str) -> Value {
    let told = ask(desk, json!({ "ask": "press" }));
    let rules = told["rules"].as_array().unwrap();
    rules
        .iter()
        .find(|held| held["rule"] == rule)
        .unwrap()
        .clone()
}

#[test]
fn a_printer_hears_what_is_in_the_way() {
    let mut poor = desk(flyer("/TrimBox [2 2 610 857]", 200));
    for (rule, status) in [
        ("fonts", "failed"),
        ("coarse", "failed"),
        ("soft", "passed"),
        ("bleed", "failed"),
        ("trim", "passed"),
        ("spots", "passed"),
        ("overprint", "passed"),
    ] {
        assert_eq!(told(&mut poor, rule)["status"], status, "{rule}");
    }
    assert_eq!(told(&mut poor, "coarse")["places"][0]["page"], 0);
    let whole = ask(&mut poor, json!({ "ask": "press" }));
    assert_eq!(whole["coarsest"], 108.0);
    assert_eq!(whole["fonts"], json!(["Helvetica"]));

    let boxes = "/TrimBox [8.5 8.5 603.5 850.5] /BleedBox [0 0 612 859]";
    let mut good = desk(flyer(boxes, 72));
    for rule in ["coarse", "soft", "bleed", "trim"] {
        assert_eq!(told(&mut good, rule)["status"], "passed", "{rule}");
    }
    let mut plain = desk(flyer("", 100));
    assert_eq!(told(&mut plain, "trim")["status"], "manual");
    assert_eq!(told(&mut plain, "soft")["status"], "manual");
}

#[test]
fn every_colour_becomes_grey_once() {
    let mut held = desk(flyer("", 72));
    let changed = act(&mut held, json!({ "on": "press", "do": "grey" }));
    assert_eq!(changed["changed"], true);
    let grey = held.save().unwrap();
    assert!(has(&unpacked(&grey), "0.309"));
    let order = json!({ "on": "press", "do": "grey" }).to_string();
    assert!(held.act(&order, None).unwrap_err().starts_with("all_grey"));
}

#[test]
fn a_copy_for_the_printer_holds_its_fonts() {
    let mut poor = desk(flyer("", 72));
    let made = poor.export(&json!({ "as": "press" }).to_string()).unwrap();
    assert_eq!(told(&mut desk(made), "fonts")["status"], "passed");
    assert_eq!(told(&mut poor, "fonts")["status"], "failed");

    let mut own = flyer("", 72);
    let at = own
        .windows(10)
        .position(|part| part == b"/Helvetica")
        .unwrap();
    own[at..at + 10].copy_from_slice(b"/Boathouse");
    let refused = desk(own).export(&json!({ "as": "press" }).to_string());
    assert_eq!(refused.unwrap_err(), "unembedded: Boathouse");
}

fn with_bleed(desk: &mut Desk) -> Desk {
    let asked = json!({ "as": "press", "bleed": true }).to_string();
    crate::made::desk(desk.export(&asked).unwrap())
}

fn edged(boxes: &str) -> Desk {
    let drawn =
        "1 0 0 rg 0 0 100 400 re f 0 0 1 rg 100 0 100 400 re f 0 1 0 rg 100 380 100 20 re f";
    desk(written(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 /MediaBox [0 0 200 400] >>".into(),
        "<< /Title (Invented card) >>".into(),
        format!("<< /Type /Page /Parent 2 0 R {boxes} /Contents 5 0 R >>"),
        stream(drawn),
    ]))
}

fn dot(desk: &mut Desk, x: usize, y: usize) -> [u8; 3] {
    let drawn = desk
        .picture(&json!({ "page": 0, "scale": 1.0 }).to_string())
        .unwrap();
    let wide = u32::from_le_bytes(drawn[..4].try_into().unwrap()) as usize;
    let at = 8 + (y * wide + x) * 4;
    drawn[at..at + 3].try_into().unwrap()
}

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];

#[test]
fn colour_runs_past_the_edge_in_a_copy_with_bleed() {
    let mut made = with_bleed(&mut edged(""));

    assert_eq!(told(&mut made, "bleed")["status"], "passed");
    assert_eq!(told(&mut made, "trim")["status"], "passed");
    assert_eq!(
        made.view().unwrap()["pages"][0]["width"]
            .as_f64()
            .unwrap()
            .round(),
        217.0
    );
    for (x, y, colour) in [
        (2, 200, RED),
        (8, 200, RED),
        (214, 200, BLUE),
        (150, 2, GREEN),
        (214, 2, GREEN),
        (2, 414, RED),
        (150, 414, BLUE),
        (150, 14, GREEN),
    ] {
        let seen = dot(&mut made, x, y);
        assert_eq!(seen, colour, "{x} {y}");
    }
}

#[test]
fn a_file_with_enough_bleed_keeps_its_pages() {
    let boxes = "/TrimBox [10 10 190 390]";
    let made = with_bleed(&mut edged(boxes));
    let page = made.view().unwrap()["pages"][0].clone();

    assert_eq!(page["width"], 200.0);
    assert!(!has(&unpacked(&made.save().unwrap()), "Bleed1"));
}

#[test]
fn a_narrow_bleed_is_widened_around_the_cutting_edge() {
    let mut made = with_bleed(&mut edged("/TrimBox [3 3 197 397]"));

    assert_eq!(told(&mut made, "bleed")["status"], "passed");
    let wide = made.view().unwrap()["pages"][0]["width"].as_f64().unwrap();
    assert_eq!(wide.round(), 211.0);
    assert_eq!(
        [dot(&mut made, 1, 200), dot(&mut made, 209, 200)],
        [RED, BLUE]
    );
}

fn ruled(first: &str, second: &str) -> Desk {
    desk(written(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [4 0 R 5 0 R] /Count 2 >>".into(),
        "<< /Title (Invented table) >>".into(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 6 0 R >>".into(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {second}] /Contents 7 0 R >>"),
        stream("0.5 w 72 700 m 500 700 l S"),
        stream(first),
    ]))
}

#[test]
fn lines_too_thin_to_print_are_named_and_thickened_in_one_step() {
    let mut poor = ruled(
        "0 w 72 700 m 500 700 l S q 0.1 0 0 0.1 0 0 cm 1 w 9 9 m 99 9 l S Q",
        "842 595",
    );
    assert_eq!(told(&mut poor, "thin")["status"], "failed");
    assert_eq!(
        told(&mut poor, "thin")["places"],
        json!([{ "page": 1, "box": null }])
    );

    act(&mut poor, json!({ "on": "press", "do": "thicken" }));
    assert_eq!(told(&mut poor, "thin")["status"], "passed");

    poor.undo().unwrap();
    assert_eq!(told(&mut poor, "thin")["status"], "failed");
}

#[test]
fn pages_of_another_size_are_named_but_not_turned_ones() {
    let mut turned = ruled("1 w 72 700 m 500 700 l S", "842 595");
    let mut other = ruled("1 w 72 700 m 500 700 l S", "420 595");

    assert_eq!(told(&mut turned, "sizes")["status"], "passed");
    assert_eq!(told(&mut other, "sizes")["status"], "manual");
    assert_eq!(told(&mut other, "sizes")["places"][0]["page"], 1);
}

#[test]
fn a_long_file_names_the_first_pages_with_thin_lines() {
    let kids: Vec<String> = (0..40).map(|at| format!("{} 0 R", 6 + at)).collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count 40 /MediaBox [0 0 595 842] >>",
            kids.join(" ")
        ),
        "<< /Title (Invented list) >>".into(),
        stream("0 w 72 700 m 500 700 l S"),
        stream("1 w 72 700 m 500 700 l S"),
    ];
    objects.extend((0..40).map(|at| {
        let drawn = if at % 2 == 0 { 5 } else { 4 };
        format!("<< /Type /Page /Parent 2 0 R /Contents {drawn} 0 R >>")
    }));
    let thin = told(&mut desk(written(&objects)), "thin");

    let places = thin["places"].as_array().unwrap();
    let pages: Vec<u64> = places
        .iter()
        .map(|at| at["page"].as_u64().unwrap())
        .collect();
    assert_eq!(pages, (0..13).map(|at| at * 2 + 1).collect::<Vec<_>>());
}

fn painted(first: &str, more: &str) -> Desk {
    let forms = "<< /Type /XObject /Subtype /Form /BBox [0 0 99 99]";
    let form = |drawn: &str| {
        format!(
            "{forms} /Length {} >>\nstream\n{drawn}\nendstream",
            drawn.len()
        )
    };
    desk(written(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".into(),
        "<< /Title (Invented card) >>".into(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 400] /Contents 5 0 R /Resources << /XObject << /F1 6 0 R >> /Font << /T1 7 0 R >> {more} >> >>"
        ),
        stream(first),
        form("0.9 0.2 0.1 rg 0 0 9 9 re f"),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into(),
    ]))
}

#[test]
fn colours_made_for_the_screen_are_told_from_those_for_paper() {
    let shared = "/ColorSpace << /C1 [/CalRGB << /WhitePoint [1 1 1] >>] /C2 /DeviceCMYK >>";
    for (drawn, status) in [
        ("0 0 0 rg 0 0 9 9 re f", "passed"),
        ("0.2 0.9 0 0 k 0 0 9 9 re f 0.4 g 9 9 9 9 re f", "passed"),
        ("/C2 cs 1 0 0 0 sc 0 0 9 9 re f", "passed"),
        ("0.9 0.2 0.1 rg 0 0 9 9 re f", "manual"),
        ("/C1 cs 0.1 0.5 0.9 sc 0 0 9 9 re f", "manual"),
        ("/F1 Do", "manual"),
    ] {
        let seen = told(&mut painted(drawn, shared), "screen");
        assert_eq!(seen["status"], status, "{drawn}");
    }
}

#[test]
fn tiny_text_comments_and_a_password_are_named() {
    let mut held = painted("BT /T1 4 Tf 20 300 Td (Small print) Tj ET", "");
    assert_eq!(told(&mut held, "tiny")["status"], "manual");
    assert_eq!(told(&mut held, "notes")["status"], "passed");
    assert_eq!(told(&mut held, "locked")["status"], "passed");
    act(
        &mut held,
        json!({ "on": "comment", "do": "note", "page": 0, "at": [90, 90], "text": "Check" }),
    );
    assert_eq!(told(&mut held, "notes")["places"][0]["page"], 0);

    let mut fine = painted("BT /T1 6 Tf 20 300 Td (Small print) Tj ET", "");
    assert_eq!(told(&mut fine, "tiny")["status"], "passed");
}

#[test]
fn a_file_with_a_password_is_looked_through_all_the_same() {
    let mut held = painted("0.9 0.2 0.1 rg 0 0 9 9 re f", "");
    act(
        &mut held,
        json!({ "on": "file", "do": "protect", "open": "open-me", "change": "change-me", "print": "high", "allow": "most", "copy": true }),
    );
    let saved = held.save().unwrap();
    for word in ["open-me", "change-me"] {
        let mut again = Desk::open("a.pdf", saved.clone(), Some(word), "Ada").unwrap();
        assert_eq!(told(&mut again, "locked")["status"], "failed");
        assert_eq!(told(&mut again, "screen")["status"], "manual", "{word}");
    }
}

#[test]
fn small_text_is_found_however_it_was_made_small() {
    for (drawn, status) in [
        (
            "q 0.2 0 0 0.2 0 0 cm BT /T1 40 Tf 99 900 Td (Fine print) Tj ET Q",
            "passed",
        ),
        (
            "q 0.2 0 0 0.2 0 0 cm BT /T1 20 Tf 99 900 Td (Fine print) Tj ET Q",
            "manual",
        ),
        (
            "BT /T1 1 Tf 12 0 0 12 20 300 Tm (Fine print) Tj ET",
            "passed",
        ),
        ("BT /T1 1 Tf 4 0 0 4 20 300 Tm (Fine print) Tj ET", "manual"),
        (
            "BT /T1 4 Tf 20 300 Td ( ) Tj /T1 12 Tf (Large) Tj ET",
            "passed",
        ),
        ("BT /T1 4 Tf 3 Tr 20 300 Td (Hidden) Tj ET", "passed"),
    ] {
        assert_eq!(
            told(&mut painted(drawn, ""), "tiny")["status"],
            status,
            "{drawn}"
        );
    }
}

#[test]
fn too_much_ink_in_one_place_is_named() {
    for (drawn, status) in [
        ("0 0 0 1 k 0 0 9 9 re f", "passed"),
        ("0.7 0.6 0.6 1 k 0 0 9 9 re f", "passed"),
        ("0.9 0.8 0.8 0.9 k 0 0 9 9 re f", "manual"),
        ("/DeviceCMYK cs 1 1 1 1 sc 0 0 9 9 re f", "manual"),
    ] {
        assert_eq!(
            told(&mut painted(drawn, ""), "heavy")["status"],
            status,
            "{drawn}"
        );
    }
}

#[test]
fn a_special_ink_is_mixed_from_the_printing_inks_in_one_step() {
    let spot = "/ColorSpace << /S1 [/Separation /Harbour#20Blue /DeviceCMYK << /FunctionType 2 /Domain [0 1] /C0 [0 0 0 0] /C1 [1 0.4 0 0.2] /N 1 >>] >>";
    let mut held = painted("/S1 cs 0.5 scn 0 0 9 9 re f", spot);
    let before = ask(&mut held, json!({ "ask": "press" }));
    assert_eq!(before["mixable"], true);
    assert_eq!(before["spots"], json!(["Harbour Blue"]));

    act(&mut held, json!({ "on": "press", "do": "mix" }));

    let after = ask(&mut held, json!({ "ask": "press" }));
    assert_eq!(
        (&after["mixable"], &after["spots"]),
        (&json!(false), &json!([]))
    );
    assert_eq!(told(&mut held, "spots")["status"], "passed");
    assert!(has(&unpacked(&held.save().unwrap()), "0.5 0.2 0 0.1 k"));
    held.undo().unwrap();
    assert_eq!(told(&mut held, "spots")["status"], "manual");
}
