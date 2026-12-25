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
