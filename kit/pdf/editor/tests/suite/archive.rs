use crate::made::{desk, has, stream, unpacked, written};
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

fn set_in(fonts: &[&str], content: &str) -> Vec<u8> {
    let names: Vec<String> = (0..fonts.len())
        .map(|at| format!("/F{at} {} 0 R", at + 6))
        .collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".into(),
        "<< /Title (Boathouse) >>".into(),
        format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents 5 0 R /Resources << /Font << {} >> >> >>",
            names.join(" ")
        ),
        stream(content),
    ];
    objects.extend(fonts.iter().map(|font| (*font).to_owned()));
    written(&objects)
}

const LINES: &str = "BT /F0 14 Tf 60 760 Td (Six gates at the boathouse, 'quoted' \\256\\257) Tj \
    /F1 14 Tf 0 -30 Td (Gr\\374\\337e: 100 \\200 \\204so\\223 \\225 a@b.example) Tj \
    /F2 14 Tf 0 -30 Td (Times, bold and\\012slanted \\201) Tj \
    /F3 14 Tf 0 -30 Td (A\\001B) Tj \
    /F4 14 Tf 0 -30 Td (4 3 \\300) Tj ET";

#[test]
fn missing_standard_fonts_are_added_to_the_file_for_the_archive() {
    let mut desk = desk(set_in(
        &[
            "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
            "<< /Type /Font /Subtype /TrueType /BaseFont /Arial,Bold /Encoding /WinAnsiEncoding /FirstChar 128 /LastChar 129 /Widths [556 750] >>",
            "<< /Type /Font /Subtype /Type1 /BaseFont /Times-BoldItalic /Encoding /WinAnsiEncoding >>",
            "<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding << /Type /Encoding /Differences [1 /adieresis] >> >>",
            "<< /Type /Font /Subtype /Type1 /BaseFont /ZapfDingbats >>",
        ],
        LINES,
    ));

    let made = desk.export(&archive()).unwrap();
    if let Ok(folder) = std::env::var("ARCHIVE_OUT") {
        std::fs::write(format!("{folder}/fonts.pdf"), &made).unwrap();
        std::fs::write(format!("{folder}/before.pdf"), desk.save().unwrap()).unwrap();
    }

    let programs = made.windows(6).filter(|part| part == b"Type1C").count();
    assert_eq!(programs, 5);
    assert!(!has(&desk.save().unwrap(), "FontFile3"));
}

#[test]
fn a_font_that_cannot_be_told_exactly_hinders_it() {
    let mut desk = desk(set_in(
        &[
            "<< /Type /Font /Subtype /Type1 /BaseFont /BoathouseScript >>",
            "<< /Type /Font /Subtype /TrueType /BaseFont /ArialNarrow /Encoding /WinAnsiEncoding /FirstChar 65 /LastChar 65 /Widths [547] >>",
        ],
        "BT /F0 14 Tf 60 760 Td (Six) Tj /F1 14 Tf (A) Tj ET",
    ));

    let mut left = hindered(&mut desk);
    left.sort_by_key(|(_, name)| name.to_string());

    assert_eq!(
        left,
        [
            ("6.2.11.4".to_owned(), json!("ArialNarrow")),
            ("6.2.11.4".to_owned(), json!("BoathouseScript"))
        ]
    );
}
