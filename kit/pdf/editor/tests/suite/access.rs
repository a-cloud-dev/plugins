use crate::made::{act, again, ask, desk, found, pages, stream, written};
use pdf_editor::Desk;
use serde_json::{Value, json};

fn judged(desk: &mut Desk, rule: &str) -> String {
    let told = ask(desk, json!({ "ask": "access" }));
    let rules = told["rules"].as_array().unwrap();
    assert_eq!(rules.len(), 32);
    rules
        .iter()
        .find(|held| held["rule"] == rule)
        .and_then(|held| held["status"].as_str())
        .unwrap()
        .to_owned()
}

fn with_a_picture() -> Vec<u8> {
    let drawn = "/Figure << /MCID 0 >> BDC q 100 0 0 50 72 600 cm /Im1 Do Q EMC";
    written(&[
        "<< /Type /Catalog /Pages 2 0 R /MarkInfo << /Marked true >> /StructTreeRoot 8 0 R >>".into(),
        "<< /Type /Pages /Kids [5 0 R] /Count 1 >>".into(),
        "<< /Title (Boathouse) >>".into(),
        "<< /Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceGray /BitsPerComponent 8 /Length 1 >>\nstream\nx\nendstream".into(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 6 0 R /StructParents 0 /Resources << /XObject << /Im1 4 0 R >> >> >>".into(),
        stream(drawn),
        "<< /Type /StructElem /S /Figure /P 9 0 R /Pg 5 0 R /K 0 >>".into(),
        "<< /Type /StructTreeRoot /K 9 0 R /ParentTree << /Nums [0 [7 0 R]] >> >>".into(),
        "<< /Type /StructElem /S /Document /P 8 0 R /K [7 0 R] >>".into(),
    ])
}

#[test]
fn what_a_file_lacks_for_screen_readers_is_told_and_mended() {
    let mut desk = desk(pages(&["Rules of the boathouse", "Second page"]));
    for rule in ["tagged-pdf", "primary-language", "title"] {
        assert_eq!(judged(&mut desk, rule), "failed", "{rule}");
    }
    assert_eq!(judged(&mut desk, "logical-reading-order"), "manual");
    let changed = act(&mut desk, json!({ "on": "access", "do": "tag" }));
    assert_eq!(
        (&changed["changed"], &changed["redraw"]),
        (&json!(true), &json!([]))
    );
    act(
        &mut desk,
        json!({ "on": "access", "do": "language", "code": "en-GB" }),
    );
    act(
        &mut desk,
        json!({ "on": "access", "do": "title", "title": "Boathouse rules" }),
    );

    let mut kept = again(&desk);
    for rule in ["tagged-pdf", "tagged-content", "primary-language", "title"] {
        assert_eq!(judged(&mut kept, rule), "passed", "{rule}");
    }
    assert_eq!(
        ask(&mut kept, json!({ "ask": "access" }))["language"],
        "en-GB"
    );
    assert_eq!(kept.view().unwrap()["about"]["title"], "Boathouse rules");
    assert_eq!(found(&mut kept, 0, "Rules of the boathouse").len(), 1);
}

#[test]
fn a_picture_gets_a_description() {
    let mut desk = desk(with_a_picture());
    assert_eq!(judged(&mut desk, "figures-alt-text"), "failed");
    let figure: Value = ask(&mut desk, json!({ "ask": "access" }))["figures"][0].clone();
    assert_eq!(
        (&figure["page"], &figure["text"]),
        (&json!(0), &Value::Null)
    );
    act(
        &mut desk,
        json!({ "on": "access", "do": "describe", "figure": figure["figure"], "text": "The roof after the storm" }),
    );

    let mut kept = again(&desk);
    assert_eq!(judged(&mut kept, "figures-alt-text"), "passed");
    let told = ask(&mut kept, json!({ "ask": "access" }));
    assert_eq!(told["figures"][0]["text"], "The roof after the storm");
}

#[test]
fn a_picture_that_only_decorates_is_no_longer_read() {
    let mut desk = desk(with_a_picture());
    let figure = ask(&mut desk, json!({ "ask": "access" }))["figures"][0]["figure"].clone();

    act(
        &mut desk,
        json!({ "on": "access", "do": "decorate", "figure": figure }),
    );

    let told = ask(&mut again(&desk), json!({ "ask": "access" }));
    assert_eq!(told["figures"], json!([]));
}
