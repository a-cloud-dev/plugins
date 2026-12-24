use crate::made::{act, desk, has, pages, stream, unpacked, written};
use pdf_editor::Desk;
use serde_json::{Value, json};

fn drawn() -> Vec<u8> {
    written(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".into(),
        "<< /Title (Boathouse) >>".into(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 5 0 R /Resources << >> >>"
            .into(),
        stream("0.2 0.4 0.6 rg 100 500 200 100 re f"),
    ])
}

fn archive() -> String {
    json!({ "as": "archive" }).to_string()
}

fn hindered(desk: &mut Desk) -> Vec<(String, Value)> {
    let refused = desk.export(&archive()).unwrap_err();
    let left: Value = serde_json::from_str(refused.strip_prefix("archive: ").unwrap()).unwrap();
    left.as_array()
        .unwrap()
        .iter()
        .map(|held| {
            (
                held["clause"].as_str().unwrap().to_owned(),
                held["name"].clone(),
            )
        })
        .collect()
}

#[test]
fn a_file_for_the_archive_says_so_and_the_open_one_stays() {
    let mut desk = desk(drawn());
    let before = desk.stamp().unwrap();

    let made = desk.export(&archive()).unwrap();

    assert!(has(&made, "pdfaid:part") && has(&unpacked(&made), "GTS_PDFA1"));
    assert_eq!(desk.stamp().unwrap(), before);
    assert!(!has(&desk.save().unwrap(), "pdfaid:part"));
}

#[test]
fn an_attached_file_hinders_it() {
    let mut desk = desk(drawn());
    desk.act(
        &json!({ "on": "file", "do": "attach", "name": "notes.txt" }).to_string(),
        Some(b"six gates".to_vec()),
    )
    .unwrap();

    assert_eq!(hindered(&mut desk), [("6.8".to_owned(), Value::Null)]);
}

#[test]
fn a_font_that_is_missing_in_the_file_hinders_it() {
    let mut desk = desk(pages(&["Boathouse"]));
    act(
        &mut desk,
        json!({ "on": "file", "do": "about", "key": "Title", "value": "Boathouse" }),
    );

    assert_eq!(
        hindered(&mut desk),
        [("6.2.11.4".to_owned(), json!("Helvetica"))]
    );
}
