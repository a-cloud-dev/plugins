#![expect(clippy::expect_used)]

use std::collections::HashMap;
use std::io::{Cursor, Read as _};

use acloud_office::{document_pdf, pdf_image_ids, plain_document};
use flate2::read::ZlibDecoder;
use serde_json::{Value, json};

fn model() -> Value {
    json!({
        "kind": "document",
        "doc": {"type": "doc", "content": [
            {"type": "heading", "attrs": {"level": 2}, "content": [{"type": "text", "text": "Plan"}]},
            {"type": "panel", "attrs": {"kind": "info"}, "content": [
                {"type": "paragraph", "content": [{"type": "text", "text": "Inside a panel "}, {"type": "status", "attrs": {"text": "done", "color": "green"}}]}
            ]},
            {"type": "toc", "attrs": {"items": []}},
            {"type": "codeBlock", "content": [{"type": "text", "text": "let a = 1;\nlet b = 2;"}]},
            {"type": "table", "content": [{"type": "tableRow", "content": [
                {"type": "tableHeader", "content": [{"type": "paragraph", "content": [{"type": "text", "text": "A"}]}]}
            ]}]}
        ]},
        "styles": [], "headers": [], "comments": [], "media": []
    })
}

fn kinds(node: &Value, out: &mut Vec<String>) {
    if let Some(kind) = node.get("type").and_then(Value::as_str) {
        out.push(kind.to_owned());
    }
    for child in node
        .get("content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        kinds(child, out);
    }
}

#[test]
fn plain_documents_hold_only_blocks_the_docx_writer_knows() {
    let plain = plain_document(&model(), "Title");
    let mut found = Vec::new();
    kinds(&plain["doc"], &mut found);
    for kind in &found {
        assert!(
            [
                "doc",
                "paragraph",
                "heading",
                "table",
                "tableRow",
                "tableCell",
                "text"
            ]
            .contains(&kind.as_str()),
            "unexpected {kind}"
        );
    }
    assert_eq!(plain["doc"]["content"][0]["content"][0]["text"], "Title");
    assert!(plain.to_string().contains("[DONE]"));
    assert!(!plain.to_string().contains("toc"));
}

fn inflated(bytes: &[u8]) -> Vec<String> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(start) = find(&bytes[from..], b"stream\n") {
        let begin = from + start + 7;
        let Some(length) = find(&bytes[begin..], b"\nendstream") else {
            break;
        };
        let mut text = String::new();
        if ZlibDecoder::new(&bytes[begin..begin + length])
            .read_to_string(&mut text)
            .is_ok()
        {
            found.push(text);
        }
        from = begin + length + 10;
    }
    found
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn cmaps(streams: &[String]) -> Vec<HashMap<u16, char>> {
    streams
        .iter()
        .filter(|text| text.contains("beginbfchar"))
        .map(|text| {
            text.lines()
                .filter_map(|line| {
                    let (cid, unicode) = line.split_once("> <")?;
                    let cid = u16::from_str_radix(cid.trim_start_matches('<'), 16).ok()?;
                    let unit = u32::from_str_radix(unicode.trim_end_matches('>'), 16).ok()?;
                    Some((cid, char::from_u32(unit)?))
                })
                .collect()
        })
        .collect()
}

fn page_text(bytes: &[u8]) -> String {
    let streams = inflated(bytes);
    let maps = cmaps(&streams);
    let mut out = String::new();
    for content in streams.iter().filter(|text| text.contains(" Tj")) {
        for line in content.lines() {
            let Some(hex) = line
                .split_once('<')
                .and_then(|(_, rest)| rest.split_once('>'))
            else {
                continue;
            };
            let cids: Vec<u16> = (0..hex.0.len() / 4)
                .filter_map(|n| u16::from_str_radix(&hex.0[n * 4..n * 4 + 4], 16).ok())
                .collect();
            let map = &maps[usize::from(line.contains("/F2 "))];
            let decoded = cids
                .iter()
                .map(|cid| map.get(cid).copied())
                .collect::<Option<String>>();
            out.push_str(&decoded.unwrap_or_default());
            out.push('\n');
        }
    }
    out
}

fn png(alpha: bool) -> Vec<u8> {
    let mut data = Vec::new();
    let image = image::RgbaImage::from_fn(4, 3, |x, _| {
        image::Rgba([200, 30, 30, if alpha && x == 0 { 0 } else { 255 }])
    });
    image
        .write_to(&mut Cursor::new(&mut data), image::ImageFormat::Png)
        .expect("png");
    data
}

fn with_image(id: i64) -> Value {
    json!({"doc": {"type": "doc", "content": [
        {"type": "paragraph", "content": [{"type": "text", "text": "before"}]},
        {"type": "image", "attrs": {"src": format!("/wiki/attachments/{id}"), "alt": "chart"}}
    ]}})
}

#[test]
fn the_pdf_is_a_well_formed_file_with_the_text_in_it() {
    let bytes = document_pdf(&model(), "Title", &[]);
    assert!(bytes.starts_with(b"%PDF-1.5"));
    assert!(bytes.ends_with(b"%%EOF\n"));
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Count 1"));
    assert!(page_text(&bytes).contains("Plan"));
    let start: usize = text
        .rsplit("startxref\n")
        .next()
        .and_then(|rest| rest.lines().next())
        .and_then(|line| line.parse().ok())
        .expect("startxref");
    assert!(bytes[start..].starts_with(b"xref"));
}

#[test]
fn text_outside_latin_one_survives_instead_of_turning_into_question_marks() {
    let words = "Preis 25 \u{20ac} \u{201e}gr\u{fc}n\u{201c} \u{41f}\u{440}\u{438}\u{432}\u{435}\u{442} \u{3b1}\u{3b2}\u{3b3} \u{10d}\u{159}";
    let doc = json!({"doc": {"type": "doc", "content": [
        {"type": "paragraph", "content": [{"type": "text", "text": words}]}
    ]}});
    let bytes = document_pdf(&doc, "\u{41f}\u{43b}\u{430}\u{43d}", &[]);
    let text = page_text(&bytes);
    assert!(text.contains(words), "{text}");
    assert!(text.contains("\u{41f}\u{43b}\u{430}\u{43d}"));
    assert!(!text.contains('?'));
    assert!(String::from_utf8_lossy(&bytes).contains("/CIDFontType2"));
}

#[test]
fn listed_images_are_embedded_and_unknown_ones_become_a_placeholder() {
    let doc = with_image(7);
    assert_eq!(pdf_image_ids(&doc), vec![7]);
    let plain = document_pdf(&doc, "", &[(7, png(false))]);
    let raw = String::from_utf8_lossy(&plain).into_owned();
    assert!(raw.contains("/Subtype /Image"));
    assert!(
        inflated(&plain)
            .iter()
            .any(|content| content.contains("/Im0 Do"))
    );
    assert!(!raw.contains("/SMask"));
    let masked = String::from_utf8_lossy(&document_pdf(&doc, "", &[(7, png(true))])).into_owned();
    assert!(masked.contains("/SMask"));
    let missing = document_pdf(&doc, "", &[(8, png(false))]);
    assert!(!String::from_utf8_lossy(&missing).contains("/Subtype /Image"));
    assert!(page_text(&missing).contains("[chart]"));
    let broken = document_pdf(&doc, "", &[(7, b"not an image".to_vec())]);
    assert!(!String::from_utf8_lossy(&broken).contains("/Subtype /Image"));
}

#[test]
fn long_documents_break_into_pages_and_stay_capped() {
    let paragraphs: Vec<Value> = (0..4000)
        .map(|n| json!({"type": "paragraph", "content": [{"type": "text", "text": format!("line {n} with some words to fill the line")}]}))
        .collect();
    let doc = json!({"doc": {"type": "doc", "content": paragraphs}});
    let text = String::from_utf8_lossy(&document_pdf(&doc, "", &[])).into_owned();
    let pages: usize = text
        .split("/Count ")
        .nth(1)
        .and_then(|rest| rest.split(' ').next())
        .and_then(|n| n.parse().ok())
        .expect("count");
    assert!((2..=400).contains(&pages));
}

#[test]
fn embeds_and_due_dates_degrade_to_links_and_text() {
    let model = json!({
        "kind": "document",
        "doc": {"type": "doc", "content": [
            {"type": "fileEmbed", "attrs": {"name": "plan.pdf", "href": "/files/folders/3?select=9"}},
            {"type": "issueEmbed", "attrs": {"key": "WEB-12", "title": "Login fails", "href": "/projects/WEB/issues/WEB-12"}},
            {"type": "paragraph", "content": [{"type": "text", "text": "Ship "}, {"type": "due", "attrs": {"date": "2026-12-24"}}]}
        ]},
        "styles": [], "headers": [], "comments": [], "media": []
    });
    let plain = plain_document(&model, "");
    let text = plain.to_string();
    assert!(text.contains("plan.pdf"));
    assert!(text.contains("WEB-12 Login fails"));
    assert!(text.contains("[2026-12-24]"));
    assert!(!text.contains("fileEmbed"));
    assert!(!text.contains("\"due\""));
}
