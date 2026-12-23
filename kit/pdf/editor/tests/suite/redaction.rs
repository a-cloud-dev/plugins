use crate::made::{act, desk, found, has, pages, stream, written};
use pdf_editor::Desk;
use serde_json::{Value, json};

fn unpacked(bytes: &[u8]) -> Vec<u8> {
    let mut out = bytes.to_vec();
    for at in 0..bytes.len().saturating_sub(8) {
        if !bytes[at..].starts_with(b"stream") || bytes[..at].ends_with(b"end") {
            continue;
        }
        let from = at
            + 6
            + bytes[at + 6..]
                .iter()
                .take_while(|byte| b"\r\n".contains(byte))
                .count();
        let plain = miniz_oxide::inflate::decompress_to_vec_zlib(&bytes[from..])
            .unwrap_or_else(|broken| broken.output);
        out.extend(plain);
    }
    out
}

fn everything(bytes: &[u8]) -> Vec<u8> {
    let mut desk = desk(bytes.to_vec());
    let count = desk.view().unwrap()["pages"].as_array().unwrap().len();
    let mut out = unpacked(bytes);
    out.extend(desk.export(r#"{"as":"txt"}"#).unwrap());
    out.extend(desk.export(r#"{"as":"xfdf"}"#).unwrap());
    out.extend(unpacked(
        &desk
            .export(&json!({ "as": "print", "pages": (0..count).collect::<Vec<_>>() }).to_string())
            .unwrap(),
    ));
    out
}

pub fn picture() -> Vec<u8> {
    let rows = "Zebra42 ".repeat(64);
    let seen =
        "BT /F1 14 Tf 72 700 Td (Zebra42 in a picture) Tj ET q 200 0 0 200 100 400 cm /Im1 Do Q";
    written(&[
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [5 0 R] /Count 1 >>".to_string(),
        "<< /Title (Zebra42) /Keywords (Zebra42) >>".to_string(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_string(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 6 0 R /Resources << /Font << /F1 4 0 R >> /XObject << /Im1 7 0 R >> >> >>".to_string(),
        stream(seen),
        format!(
            "<< /Type /XObject /Subtype /Image /Width 8 /Height 64 /ColorSpace /DeviceGray /BitsPerComponent 8 /Length {} >>\nstream\n{rows}\nendstream",
            rows.len()
        ),
    ])
}

fn blacked(desk: &mut Desk, parts: Value, clean: bool) -> Vec<u8> {
    act(desk, json!({ "on": "mark", "do": "cover", "parts": parts }));
    desk.export(&json!({ "as": "black", "clean": clean }).to_string())
        .unwrap()
}

#[test]
fn a_picture_and_its_file_data_lose_what_was_covered() {
    let mut desk = desk(picture());
    assert!(has(&everything(&desk.save().unwrap()), "Zebra42"));
    let words = found(&mut desk, 0, "Zebra42");
    let parts =
        json!([{ "page": 0, "boxes": words }, { "page": 0, "boxes": [[95, 237, 210, 210]] }]);
    let saved = blacked(&mut desk, parts, true);
    assert!(!has(&everything(&saved), "Zebra42"));
    assert_eq!(
        found(&mut crate::made::desk(saved), 0, "in a picture").len(),
        1
    );
}

#[test]
fn a_part_of_a_picture_can_be_covered() {
    let mut desk = desk(picture());
    let words = found(&mut desk, 0, "Zebra42");
    let parts =
        json!([{ "page": 0, "boxes": words }, { "page": 0, "boxes": [[95, 237, 80, 210]] }]);
    let saved = blacked(&mut desk, parts, true);
    let all = everything(&saved);
    assert!(!has(&all, "Zebra42"));
    assert!(!has(&all, "Zeb"));
}

#[test]
fn earlier_versions_inside_the_file_are_gone() {
    let mut bytes = pages(&["Zebra42 was here first"]);
    let start = String::from_utf8_lossy(&bytes);
    let table: usize = start
        .rsplit("startxref\n")
        .next()
        .and_then(|rest| rest.lines().next())
        .and_then(|line| line.parse().ok())
        .unwrap();
    let place = bytes.len();
    let newer = format!(
        "6 0 obj\n{}\nendobj\n",
        stream("BT /F1 14 Tf 72 760 Td (Nothing to see) Tj ET")
    );
    let next = place + newer.len();
    bytes.extend(newer.bytes());
    bytes.extend(
        format!("xref\n6 1\n{place:010} 00000 n \ntrailer\n<< /Size 7 /Root 1 0 R /Prev {table} >>\nstartxref\n{next}\n%%EOF\n").bytes(),
    );
    let mut desk = desk(bytes);
    assert_eq!(found(&mut desk, 0, "Zebra42").len(), 0);
    assert!(has(&desk.save().unwrap(), "Zebra42"));
    let boxes = found(&mut desk, 0, "Nothing");
    let saved = blacked(&mut desk, json!([{ "page": 0, "boxes": boxes }]), false);
    let all = everything(&saved);
    assert!(!has(&all, "Zebra42"));
    assert!(!has(&all, "Nothing"));
}

#[test]
fn notes_and_details_go_too_and_the_open_file_stays() {
    let mut desk = secret();
    act(
        &mut desk,
        json!({ "on": "file", "do": "about", "key": "Subject", "value": "Zebra42" }),
    );
    let parts: Vec<_> = (0..2)
        .map(|page| json!({ "page": page, "boxes": found(&mut desk, page, "Zebra42") }))
        .collect();
    let saved = blacked(&mut desk, json!(parts), true);
    assert!(!has(&everything(&saved), "Zebra42"));
    assert_eq!(found(&mut desk, 0, "Zebra42").len(), 1);
}

fn secret() -> Desk {
    let mut desk = desk(pages(&[
        "Account Zebra42 stays secret\nThis line stays",
        "Zebra42 again",
    ]));
    act(
        &mut desk,
        json!({ "on": "comment", "do": "note", "page": 0, "at": [80, 75], "text": "Zebra42 is the number" }),
    );
    desk
}

#[test]
fn blacked_out_words_are_gone_from_the_saved_bytes() {
    let mut desk = secret();
    let parts: Vec<_> = (0..2)
        .map(|page| json!({ "page": page, "boxes": found(&mut desk, page, "Zebra42") }))
        .collect();
    act(
        &mut desk,
        json!({ "on": "mark", "do": "cover", "parts": parts }),
    );
    assert!(
        has(&desk.save().unwrap(), "Zebra42"),
        "a mark alone removes nothing"
    );
    act(&mut desk, json!({ "on": "mark", "do": "black" }));
    act(
        &mut desk,
        json!({ "on": "file", "do": "clean", "which": ["comments"] }),
    );
    let saved = desk.save().unwrap();
    assert!(!has(&everything(&saved), "Zebra42"));
    let mut again = crate::made::desk(saved);
    assert_eq!(found(&mut again, 0, "This line stays").len(), 1);
    assert_eq!(found(&mut again, 0, "stays secret").len(), 1);
}

#[test]
fn words_left_elsewhere_are_told() {
    let mut desk = desk(pages(&["Account Zebra42 stays secret"]));
    act(
        &mut desk,
        json!({ "on": "file", "do": "addBookmark", "index": 0, "title": "Zebra42", "page": 0 }),
    );
    let boxes = found(&mut desk, 0, "Zebra42");
    act(
        &mut desk,
        json!({ "on": "mark", "do": "cover", "parts": [{ "page": 0, "boxes": boxes }] }),
    );
    let answer = act(&mut desk, json!({ "on": "mark", "do": "black" }));
    assert_eq!(answer["notices"][0]["kind"], "elsewhere");
    assert_eq!(answer["notices"][0]["bookmarks"], 1);
}
